# Piexec

## Overview
A simple CLI tool which can take a yaml file containing command definitions and convert them into the MessagePack format and send them over the selected network protocol to a target device

## Command-Line Usage

### Basic Commands (no parameters)
```bash
# Turn LED on
cargo run -- -i <target ip> -p <target port> -m tcp -f commands.yaml -c led_on

# Turn LED off
cargo run -- -i <target ip> -p <target port> -m udp -f commands.yaml -c led_off

# Toggle LED
cargo run -- -i <target ip> -p <target port> -m tcp -f commands.yaml -c led_toggle
```

### Commands with Parameters
```bash
# Set LED brightness
cargo run -- -i <target ip> -p <target port> -m tcp \
  -f commands.yaml -c led_brightness \
  -P brightness=75

# Control RGB LED
cargo run -- -i <target ip> -p <target port> -m tcp \
  -f commands.yaml -c rgb_control \
  -P red=255 -P green=128 -P blue=0

# RGB with transition time
cargo run -- -i <target ip> -p <target port> -m tcp \
  -f commands.yaml -c rgb_control \
  -P red=255 -P green=0 -P blue=255 -P transition=500

# Motor control
cargo run -- -i <target ip> -p <target port> -m tcp \
  -f commands.yaml -c motor_speed \
  -P speed=100 -P direction=reverse
```

## YAML File Structure

### Simple Commands
Commands with a single string value:
```yaml
led_on:
  action: led_control
  payload:
    type: simple
    value: "on"
```

### Structured Commands with Parameters
Commands with multiple fields, some static and some from CLI parameters:
```yaml
led_brightness:
  action: led_control
  payload:
    type: structured
    fields:
      command:
        type: static
        value: "brightness"
      brightness:
        type: parameter
        name: brightness        # CLI parameter name
        data_type: integer      # string, integer, float, boolean
        required: true          # Is this parameter mandatory?
```

### Parameters with Defaults
```yaml
rgb_control:
  action: rgb_control
  payload:
    type: structured
    fields:
      transition_time:
        type: parameter
        name: transition
        data_type: integer
        required: false
        default: 0            # Default value if not provided
```

## Adding New Commands

1. Open `commands.yaml`
2. Add your new command following the structure above
3. No Rust code changes needed!
4. Run your program with the new command name

Example - adding a servo control command:
```yaml
servo_angle:
  action: servo_control
  payload:
    type: structured
    fields:
      servo_id:
        type: parameter
        name: servo
        data_type: integer
        required: true
      angle:
        type: parameter
        name: angle
        data_type: integer
        required: true
      speed:
        type: parameter
        name: speed
        data_type: integer
        required: false
        default: 100
```

Then use it:
```bash
cargo run -- -i <target ip> -p <target port> -m tcp \
  -f commands.yaml -c servo_angle \
  -P servo=1 -P angle=90 -P speed=50
```

## Data Types

- **string**: Text values
- **integer**: Whole numbers (i64)
- **float**: Decimal numbers (f64)
- **boolean**: true/false values

## MessagePack Output

The system automatically converts your YAML definitions into MessagePack format:
```json
{
  "action": "led_control",
  "payload": {
    "command": "brightness",
    "brightness": 75
  }
}
```

This JSON structure is then serialized to MessagePack and sent over TCP or UDP.