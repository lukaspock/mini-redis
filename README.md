# mini-redis
 
A simplified Redis clone built from scratch in Rust, with its own RESP parser over raw TCP. Learning project, not production software.
 
## Features
 
- Listens on `127.0.0.1:6379` and speaks RESP (arrays of bulk strings)
- Handles requests that arrive in pieces (TCP is a byte stream, not messages)
- One thread per connection, shared in-memory store (`Arc<Mutex<HashMap>>`)
- Works with the official `redis-cli`
 
## Commands
 
| Command | Reply |
|---|---|
| `SET key value` | `+OK` |
| `GET key` | bulk string, or nil if the key does not exist |
| anything else | `-UNKNOWN COMMAND` |
 
## Run it
 
```bash
cargo run
```
 
In a second terminal:
 
```bash
redis-cli SET name Lukas
redis-cli GET name
```
 
Note: stop any real Redis server first, otherwise port 6379 is already in use.
 
## Known issues / planned
 
- [ ] Multi-digit lengths and element counts (`$24`, `*10`)
- [ ] `PING`, `ECHO`, `DEL`, `EXISTS`
- [ ] `SET` with expiry (`EX` / `PX`)
- [ ] Parser tests
- [ ] Persistence, more data types, async I/O
 
