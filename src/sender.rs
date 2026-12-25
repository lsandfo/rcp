use std::fs;
use std::io::Write;
use std::net;

/// Client contains the listener, which contains a connection to the target, as TCPStream and the file to send in the data field as `Vec<u8>`
pub struct Client {
    pub listener: net::TcpStream,
    data_name: Option<String>,
    data: Option<Vec<u8>>,
    sha: [u8; 32],
}
/// new takes the target IP and path to the file to be sent. It reads the file as `Vec<u8>` into the data field.
/// It also creates a new connection to the target and fails to create an instance if the connection fails.
impl Client {
    pub fn new(ip: &str, file: &str) -> Result<Client, Box<dyn std::error::Error>> {
        let raw_file = fs::read(file)?;
        let sha: [u8; 32] = super::crypt::get_hash(&String::from_utf8_lossy(&raw_file));

        Ok(Client {
            listener: net::TcpStream::connect(format!("{ip}:9080"))?,
            data: Some(raw_file),
            data_name: Some(file.to_string()),
            sha,
        })
    }

    /// send tries to send the `data` field to the target, returning a Result with an empty Ok or an Error.
    /// After reading the file and create a checksum, it will look for the `RCP_KEY` env var as encryption password.
    /// If not set, it will use "R3m0teCop5" as fallback password.
    pub fn send(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let key: String = std::env::var("RCP_KEY").unwrap_or("R3m0teCop5".to_string());
        let name_size = u32::try_from(
            self.data_name
                .as_deref()
                .ok_or("data_name not set or missing!")?
                .len(),
        )?;
        self.listener.write_all(&self.sha)?;
        self.listener.write_all(&name_size.to_be_bytes())?;
        self.listener
            .write_all(self.data_name.clone().unwrap().as_bytes())?;

        self.listener.write_all(
            super::crypt::encrypt(
                self.data.clone().unwrap().as_ref(),
                &super::crypt::get_hash(&key),
            )?
            .as_ref(),
        )?;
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
