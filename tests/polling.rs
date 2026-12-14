#![cfg(feature = "client")]

use std::pin::pin;
use std::time::Duration;

use futures::StreamExt;
use megaphone::client::{model::StreamSpec, MegaphoneClient};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;

const DEADLINE: Duration = Duration::from_secs(5);

async fn accept_poll(listener: &TcpListener) -> TcpStream {
    let (mut connection, _) = timeout(DEADLINE, listener.accept()).await.unwrap().unwrap();
    let mut request = Vec::new();
    while !request.ends_with(b"\r\n\r\n") {
        request.push(
            timeout(DEADLINE, connection.read_u8())
                .await
                .unwrap()
                .unwrap(),
        );
    }
    assert!(request.starts_with(b"GET /read/channel HTTP/1.1\r\n"));
    connection
}

async fn send_chunk(connection: &mut TcpStream, data: &[u8]) {
    connection
        .write_all(format!("{:x}\r\n", data.len()).as_bytes())
        .await
        .unwrap();
    connection.write_all(data).await.unwrap();
    connection.write_all(b"\r\n").await.unwrap();
}

async fn initialize() -> anyhow::Result<StreamSpec> {
    Ok(StreamSpec {
        channel: "channel".into(),
        streams: vec!["updates".into()],
    })
}

#[tokio::test]
async fn retries_busy_reassembles_records_and_ends_on_expired_channel() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/read", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let started_at = tokio::time::Instant::now();
        let mut busy = accept_poll(&listener).await;
        busy.write_all(b"HTTP/1.1 409 Conflict\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        drop(busy);

        let mut stream = accept_poll(&listener).await;
        assert!(started_at.elapsed() >= Duration::from_millis(200));
        stream
            .write_all(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
            )
            .await
            .unwrap();

        let first = "{\"sid\":\"updates\",\"eid\":\"1\",\"ts\":\"2026-01-01T00:00:00Z\",\"body\":\"caffè\"}\n";
        let second = "{\"sid\":\"updates\",\"eid\":\"2\",\"ts\":\"2026-01-01T00:00:00Z\",\"body\":\"second\"}\n";
        let split = first.find('è').unwrap() + 1;
        send_chunk(&mut stream, &first.as_bytes()[..split]).await;
        let rest = format!("\n{first}{second}");
        let mut chunk = first.as_bytes()[split..].to_vec();
        chunk.extend_from_slice(rest.as_bytes());
        send_chunk(&mut stream, &chunk).await;
        stream.write_all(b"0\r\n\r\n").await.unwrap();
        drop(stream);

        let mut expired = accept_poll(&listener).await;
        expired
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
    });

    let mut client = MegaphoneClient::new(&url, 2);
    let mut events = pin!(client
        .new_unbounded_stream::<_, _, _, String>(|_| initialize())
        .await
        .unwrap());
    assert_eq!(
        timeout(DEADLINE, events.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap(),
        "caffè"
    );
    assert_eq!(
        timeout(DEADLINE, events.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap(),
        "second"
    );
    assert!(timeout(DEADLINE, events.next()).await.unwrap().is_none());
    server.await.unwrap();
}

#[tokio::test]
async fn dropping_last_subscription_closes_an_idle_response() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/read", listener.local_addr().unwrap());
    let mut client = MegaphoneClient::new(&url, 2);
    let events = client
        .new_unbounded_stream::<_, _, _, String>(|_| initialize())
        .await
        .unwrap();
    let mut connection = accept_poll(&listener).await;
    connection
        .write_all(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n")
        .await
        .unwrap();
    drop(events);
    let mut received = [0];
    assert_eq!(
        timeout(DEADLINE, connection.read(&mut received))
            .await
            .unwrap()
            .unwrap(),
        0
    );
}
