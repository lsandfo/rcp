use std::fs::write;
use std::{io::Read, net};

pub struct Server {
    listener: net::TcpListener,
    data_name: Option<String>,
    data: Option<Vec<u8>>,
    sha: Option<[u8; 32]>,
}

impl Server {
    /// new returns a new Server instance, which acts as a listener to receive data.
    /// It takes the name of the file to be received as an argument and binds itself to port `0.0.0.0:9080` via TCP.
    pub fn new() -> Result<Server, Box<dyn std::error::Error>> {
        Ok(Server {
            listener: net::TcpListener::bind("0.0.0.0:9080")?,
            data_name: None,
            data: None,
            sha: None,
        })
    }

    /// listen starts the TCP listener and waits for a new connection.
    /// It will read the first 8 bytes to get the length of the file name, read the found bytes into the `data_name` field
    /// and then read the rest of the stream, try to get the `RCP_KEY` env for decryption or use the fallback for that, and save it in the `data` field.
    pub fn listen(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let key: String = std::env::var("RCP_KEY").unwrap_or("R3m0teCop5".to_string());
        let mut buf_data: Vec<u8> = Vec::new();
        let mut client = self.listener.incoming().next().unwrap()?;
        let mut sha1_buf: [u8; 32] = [0u8; 32];
        let mut size_buf: [u8; 4] = [0u8; 4];
        client.read_exact(&mut sha1_buf)?;
        client.read_exact(&mut size_buf)?;
        let name_len = u32::from_be_bytes(size_buf) as usize;
        let mut name_buf = vec![0u8; name_len];
        client.read_exact(&mut name_buf)?;
        client.read_to_end(&mut buf_data)?;
        self.data = Some(super::crypt::decrypt(
            buf_data,
            &super::crypt::get_hash(&key),
        )?);
        self.data_name = Some(String::from_utf8(name_buf)?);
        self.sha = Some(sha1_buf);
        Ok(())
    }

    /// check_sha compares the received sha value with a newly generated one from the received file.
    pub fn check_sha(&self) -> bool {
        let data_sha: [u8; 32] = super::crypt::get_hash(&String::from_utf8_lossy(
            self.data.as_deref().unwrap_or(&[0u8; 32]),
        ));
        data_sha == self.sha.unwrap_or([0u8; 32])
    }

    /// save will save the content of the `data` field in a file named by the `data_name` field.
    pub fn save(&mut self) -> Result<(), std::io::Error> {
        write(
            self.data_name.as_deref().unwrap(),
            self.data.as_deref().unwrap(),
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod testing {

    use super::*;
    use std::fs::{read_to_string, remove_file};

    #[test]
    fn test_lister() {
        let mut test_server = Server::new().unwrap();
        test_server.listen().unwrap();
        assert_eq!(
            "Hello World",
            String::from_utf8(test_server.data.clone().unwrap()).unwrap()
        );
        assert_eq!("testfile.txt", test_server.data_name.clone().unwrap());
        test_server.save().unwrap();
        assert_eq!("Hello World", read_to_string("testfile.txt").unwrap());
        assert!(test_server.check_sha());
        remove_file("testfile.txt").unwrap();
    }
}
