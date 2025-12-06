.PHONY: run build test clean help

# Default target
help:
	@echo "Advent of Code 2025 - Makefile Commands"
	@echo "========================================"
	@echo "make run DAY=<day> PART=<part>  - Run a specific day and part"
	@echo "make build                       - Build the project"
	@echo "make test                        - Run all tests"
	@echo "make clean                       - Clean build artifacts"
	@echo ""
	@echo "Example: make run DAY=1 PART=1"

# Run a specific day and part
run:
ifndef DAY
	$(error DAY is not set. Usage: make run DAY=<day> PART=<part>)
endif
ifndef PART
	$(error PART is not set. Usage: make run DAY=<day> PART=<part>)
endif
	cargo run -- --day $(DAY) --part $(PART)

# Build the project
build:
	cargo build --release

# Run tests
test:
	cargo test

# Clean build artifacts
clean:
	cargo clean
