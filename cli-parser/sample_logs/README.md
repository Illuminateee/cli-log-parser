# CLI Log Parser Sample Files

This directory contains sample log files in different formats to test the CLI log parser:

## Files

### application.log
Standard application log format with:
- Timestamps in ISO format
- Log levels in brackets
- Component names in brackets  
- Thread names in parentheses
- Structured messages

Example line:
```
2023-09-18 08:30:15.123 [INFO] [WebServer] (main-thread) Server starting on port 8080
```

### json_format.log
JSON structured logs with:
- ISO timestamp fields
- Level and component fields
- Additional context fields
- Request tracing IDs

Example line:
```json
{"timestamp": "2023-09-18T10:30:15.123Z", "level": "INFO", "component": "APIGateway", "message": "Request received"}
```

### syslog_format.log
Traditional syslog format with:
- BSD syslog timestamp format
- Hostname and process information
- Process IDs in brackets
- Various system components

Example line:
```
Sep 18 10:15:30 web-server nginx[1234]: 192.168.1.10 - - [18/Sep/2023:10:15:30 +0000] "GET /index.html HTTP/1.1" 200 1024
```

### apache_access.log
Apache Common Log Format with:
- IP addresses
- Timestamps in Apache format
- HTTP methods and status codes
- User agents and referrers

Example line:
```
192.168.1.100 - - [18/Sep/2023:08:30:15 +0000] "GET /index.html HTTP/1.1" 200 1024 "https://google.com" "Mozilla/5.0..."
```

## Usage Examples

Parse all files with default settings:
```bash
cargo run -- sample_logs/*.log
```

Filter by error level:
```bash
cargo run -- sample_logs/application.log --level error
```

Search for specific text:
```bash
cargo run -- sample_logs/*.log --search "database"
```

Output as JSON:
```bash
cargo run -- sample_logs/json_format.log --output json
```

Show statistics:
```bash
cargo run -- sample_logs/*.log --stats
```

Complex filtering:
```bash
cargo run -- sample_logs/*.log --level warn --start "2023-09-18 08:45:00" --component WebServer --output table
```