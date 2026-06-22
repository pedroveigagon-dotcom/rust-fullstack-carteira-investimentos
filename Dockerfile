FROM rust:latest

# Install system dependencies required to compile C-based libraries (like boring-sys)
RUN apt-get update && apt-get install -y \
    cmake \
    clang \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy dependency files
COPY Cargo.toml Cargo.lock ./

# Pre-fetch dependencies to leverage Docker layer caching
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo fetch

# Copy the actual source files and templates
COPY . .

# Run the application
CMD ["cargo", "run"]
