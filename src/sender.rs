use sha1_checked::Digest;
use sha1_checked::Sha1;
use std::fs;
use std::io::Write;
use std::net;

/// Client contains the listener, which contains a connection to the target, as TCPStream and the file to send in the data field as `Vec<u8>`
pub struct Client {
    pub listener: net::TcpStream,
    data_name: Option<String>,
    data: Option<Vec<u8>>,
    sha1: [u8; 20],
}
/// new takes the target IP and path to the file to be sent. It reads the file as `Vec<u8>` into the data field.
/// It also creates a new connection to the target and fails to create an instance if the connection fails.
impl Client {
    pub fn new(ip: &str, file: &str) -> Result<Client, Box<dyn std::error::Error>> {
        let raw_file = fs::read(file)?;
        let sha: [u8; 20] = Sha1::digest(&raw_file).into();
        Ok(Client {
            listener: net::TcpStream::connect(format!("{ip}:9080"))?,
            data: Some(raw_file),
            data_name: Some(file.to_string()),
            sha1: sha,
        })
    }

    /// send tries to send the `data` field to the target, returning a Result with an empty Ok or an Error.
    pub fn send(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let name_size = u32::try_from(
            self.data_name
                .as_deref()
                .ok_or("data_name not set or missing!")?
                .len(),
        )?;
        self.listener.write_all(&self.sha1)?;
        self.listener.write_all(&name_size.to_be_bytes())?;
        self.listener
            .write_all(self.data_name.clone().unwrap().as_bytes())?;

        self.listener
            .write_all(self.data.clone().unwrap().as_ref())?;
        self.listener.flush().expect("Can't send all data.");
        Ok(())
    }
}

#[cfg(test)]
mod testing {
    use super::*;

    #[test]
    fn test_send() {
        fs::write("testfile.txt", "Hello World".as_bytes()).unwrap();
        let mut client = Client::new("localhost", "testfile.txt").unwrap();
        assert_eq!("testfile.txt", client.data_name.clone().unwrap());
        assert_eq!(
            "Hello World",
            String::from_utf8(client.data.clone().unwrap()).unwrap()
        );
        fs::remove_file("testfile.txt").unwrap();
        client.send().unwrap();
    }
}
