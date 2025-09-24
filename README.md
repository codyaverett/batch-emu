# Batch Emulator

A comprehensive Rust-based batch command emulator that can run Windows batch scripts with full feature support.

## Features

### Core Features
- **Full Batch Syntax Support**: Parses and executes standard batch file syntax
- **Interactive Shell**: REPL environment for running batch commands
- **Script Execution**: Run .bat and .cmd files directly
- **Cross-Platform**: Works on Linux, macOS, and Windows

### Supported Commands

#### Built-in Commands
- `echo` - Display messages
- `cd/chdir` - Change directory
- `dir` - List directory contents
- `cls` - Clear screen
- `copy/xcopy` - Copy files and directories
- `move` - Move files
- `ren/rename` - Rename files
- `del/erase` - Delete files
- `rd/rmdir` - Remove directories
- `md/mkdir` - Create directories
- `type` - Display file contents
- `more` - Display output one screen at a time
- `find/findstr` - Search for text in files
- `sort` - Sort input
- `date/time` - Display or set date/time
- `title` - Set console window title
- `color` - Set console colors
- `ver` - Display version
- `path` - Display or set PATH
- `prompt` - Change command prompt
- `pushd/popd` - Push/pop directory stack
- `start` - Start a program
- `hostname/whoami` - System information
- And many more...

#### Control Flow
- `if/else` - Conditional execution
- `for` - Loop constructs
- `goto` - Jump to labels
- `call` - Call subroutines or external scripts
- `exit` - Exit script or shell
- `pause` - Pause execution

#### Variables & Environment
- `set` - Set environment variables
- Variable expansion with `%VAR%`
- Special variables: `%CD%`, `%DATE%`, `%TIME%`, `%RANDOM%`, etc.
- Arithmetic operations with `set /a`
- User input with `set /p`
- Delayed expansion with `!VAR!`

#### Advanced Features
- Piping with `|`
- Input/output redirection (`>`, `>>`, `<`, `2>`, `2>>`)
- Command chaining with `&` and `&&`
- Labels and subroutines
- Error level handling
- Glob patterns and wildcards
- Command-line arguments (`%0`, `%1`, `%*`, etc.)

## Installation

### Prerequisites
- Rust 1.70 or higher
- Cargo (comes with Rust)

### Build from Source
```bash
git clone https://github.com/yourusername/batch-emulator.git
cd batch-emulator
cargo build --release
```

The binary will be available at `target/release/batch-emulator`

## Usage

### Interactive Shell
```bash
# Start the interactive shell
./batch-emulator

# Or with echo mode enabled
./batch-emulator --echo
```

### Run a Script
```bash
# Execute a batch script
./batch-emulator run script.bat

# Or using the file flag
./batch-emulator -f script.bat

# With arguments
./batch-emulator run script.bat arg1 arg2 arg3

# With verbose output
./batch-emulator -v run script.bat
```

### Execute Single Command
```bash
# Run a single command
./batch-emulator -c "echo Hello, World!"
```

### Parse Without Executing
```bash
# Parse and validate a script
./batch-emulator parse script.bat
```

## Examples

### Hello World
```batch
@echo off
echo Hello, World!
pause
```

### Variables and Arithmetic
```batch
@echo off
set NAME=John
set /a AGE=25+5
echo Hello %NAME%, you are %AGE% years old.
```

### Control Flow
```batch
@echo off
for %%i in (1 2 3 4 5) do echo Number: %%i

if exist file.txt (
    echo File exists
) else (
    echo File not found
)

:loop
echo In loop
goto end

:end
echo Done
```

### File Operations
```batch
@echo off
echo Creating files...
echo Content > file1.txt
copy file1.txt file2.txt
dir *.txt
del *.txt
```

## Architecture

The emulator consists of several key modules:

1. **Parser** (`src/parser.rs`): Tokenizes and parses batch script syntax using the `nom` parser combinator library
2. **Executor** (`src/executor.rs`): Executes parsed statements with proper control flow
3. **Environment** (`src/environment.rs`): Manages variables, environment, and variable expansion
4. **Built-ins** (`src/builtins.rs`): Implements all built-in batch commands
5. **CLI** (`src/main.rs`): Command-line interface and REPL

## Limitations

While this emulator aims for 100% compatibility, some limitations exist:

- Some Windows-specific system commands may not work on other platforms
- COM/ActiveX scripting features are not supported
- Some advanced Windows-only features may have limited support

## Contributing

Contributions are welcome! Please feel free to submit issues and pull requests.

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- Built with Rust and the excellent `nom` parser combinator library
- Inspired by the need for cross-platform batch script execution