use std::collections::HashMap;
use std::error::Error;
use std::io::Write;
use std::net::TcpListener;
use std::str::Bytes;
use std::sync::{Arc, Mutex};
use std::{io::Read, net::TcpStream};
use std::{thread, usize};

#[derive(Debug)]
enum ErrorType {
    InvalidSyntax,
    Unfinished,
    ProgrammError,
}

fn main() -> Result<(), Box<dyn Error>> {
    let addr = "127.0.0.1:6379";

    let map: Arc<Mutex<HashMap<Vec<u8>, Vec<u8>>>> =
        Arc::new(Mutex::new(HashMap::<Vec<u8>, Vec<u8>>::new()));

    let listener = TcpListener::bind(addr)?;

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let map = Arc::clone(&map);
                thread::spawn(|| handle_connection(stream, map));
            }
            Err(e) => eprintln!("accept fehlgeschlagen: {e}"),
        }
    }

    Ok(())
}

fn handle_connection(mut stream: TcpStream, map: Arc<Mutex<HashMap<Vec<u8>, Vec<u8>>>>) {
    let mut buf = [0u8; 4096];
    let mut vec = Vec::<u8>::new();

    loop {
        match stream.read(&mut buf) {
            Ok(0) => {
                break;
            }
            Ok(n) => {
                vec.extend_from_slice(&buf[0..n]);

                let result = handle_request(&mut vec);

                match result {
                    Ok(v) => {
                        println!("{:?}", v);

                        match v[0].as_slice() {
                            b"GET" => {
                                if v.len() < 2 {
                                    let v = "-ERROR\r\n".as_bytes();
                                    let result: Result<(), std::io::Error> = stream.write_all(v);
                                    break;
                                }
                                {
                                    let m = map.lock().unwrap();
                                    let val = m.get(&v[1]).unwrap();

                                    let mut antwort = Vec::<u8>::new();
                                    antwort.extend_from_slice(
                                        format!("${}\r\n", val.len()).as_bytes(),
                                    );
                                    antwort.extend_from_slice(&val);
                                    antwort.extend_from_slice(b"\r\n");

                                    let result = stream.write_all(&antwort);

                                    match result {
                                        Ok(_) => {
                                            println!("Writen funktioniert : {:?}", v);
                                        }
                                        Err(_) => {
                                            eprint!("TOT beim writen");
                                        }
                                    }
                                }
                            }
                            b"SET" => {
                                if v.len() < 3 {
                                    let v = "-ERROR\r\n".as_bytes();
                                    let result = stream.write_all(v);
                                    break;
                                }

                                map.lock().unwrap().insert(v[1].clone(), v[2].clone());

                                let val = b"+OK\r\n";
                                let result = stream.write_all(val);

                                match result {
                                    Ok(_) => {
                                        println!("Writen funktioniert : {:?}", v);
                                    }
                                    Err(_) => {
                                        eprint!("TOT beim writen");
                                    }
                                }
                            }
                            _ => {
                                let v = "-UNKNOWN COMMAND\r\n".as_bytes();
                                let result = stream.write_all(v);

                                match result {
                                    Ok(_) => {
                                        println!("Writen funktioniert : {:?}", v);
                                    }
                                    Err(_) => {
                                        eprint!("TOT beim writen");
                                    }
                                }
                            }
                        }
                    }

                    Err(e) => {
                        println!("ERROR {:?}", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("Error with reading - {}", e);
                break;
            }
        }
    }
}

fn handle_request(buf: &mut Vec<u8>) -> Result<Vec<Vec<u8>>, ErrorType> {
    let mut idx = 0;

    let mut noe: u8 = 0;
    let mut elements = Vec::<Vec<u8>>::new();

    while idx < buf.len() {
        if noe != 0 && noe == elements.len() as u8 {
            break;
        }

        let v = *buf.get(idx).ok_or(ErrorType::Unfinished)?;

        if v == b'*' {
            // WENN ANZAHL MEHRSTELLIG IS WÜRDE ES NICHT FUNKTIONIEREN
            let noe_as_asci = *buf.get(idx + 1).ok_or(ErrorType::Unfinished)?;
            noe = (noe_as_asci - b'0');
            idx += 2;
            continue;
        }

        if v == b'\n' || v == b'\r' {
            idx += 1;
            continue;
        }

        if v == b'$' {
            let numer_of_bytes = *buf.get(idx + 1).ok_or(ErrorType::Unfinished)? - b'0';
            let mut text = Vec::<u8>::new();
            let mut counter = 1;

            let next1 = *buf.get(idx + 2).ok_or(ErrorType::Unfinished)?;
            let next2 = *buf.get(idx + 3).ok_or(ErrorType::Unfinished)?;

            if next1 != b'\r' || next2 != b'\n' {
                return Err(ErrorType::InvalidSyntax);
            }

            idx += 4;

            while counter <= numer_of_bytes {
                let value = *buf.get(idx).ok_or(ErrorType::Unfinished)?;
                text.push(value);
                idx += 1;
                counter += 1;
            }

            elements.push(text);

            let next1 = *buf.get(idx).ok_or(ErrorType::Unfinished)?;
            let next2 = *buf.get(idx + 1).ok_or(ErrorType::Unfinished)?;

            if next1 != b'\r' || next2 != b'\n' {
                return Err(ErrorType::InvalidSyntax);
            }

            idx += 2;
        }

        if v == b'+' {
            let text = Vec::<u8>::new();

            while *buf.get(idx).ok_or(ErrorType::Unfinished)? != b'\n' {
                idx += 1;
            }

            elements.push(text);
        }
    }

    if noe != elements.len() as u8 {
        return Err(ErrorType::Unfinished);
    }

    buf.drain(..idx);

    Ok(elements)
}
