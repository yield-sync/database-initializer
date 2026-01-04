#!/bin/bash

# Database Initializer - Run Examples
# This script provides examples of how to run the database initializer with different configurations

echo "Database Initializer - Run Examples"
echo "==================================="

# Example 1: Run with default connection (root:password@localhost:3306)
echo ""
echo "Example 1: Default connection"
echo "-----------------------------"
echo "cargo run"
echo ""

# Example 2: Run with custom MySQL connection
echo "Example 2: Custom MySQL connection"
echo "----------------------------------"
echo "DATABASE_URL=\"mysql://myuser:mypassword@localhost:3306\" cargo run"
echo ""

# Example 3: Run with remote MySQL server
echo "Example 3: Remote MySQL server"
echo "------------------------------"
echo "DATABASE_URL=\"mysql://username:password@remote-host:3306\" cargo run"
echo ""

# Example 4: Run with Docker MySQL container
echo "Example 4: Docker MySQL container"
echo "---------------------------------"
echo "# First start MySQL container:"
echo "docker run --name mysql-db -e MYSQL_ROOT_PASSWORD=rootpassword -p 3306:3306 -d mysql:8.0"
echo ""
echo "# Then run the initializer:"
echo "DATABASE_URL=\"mysql://root:rootpassword@localhost:3306\" cargo run"
echo ""

# Example 5: Set environment variable and run
echo "Example 5: Using environment variable"
echo "------------------------------------"
echo "export DATABASE_URL=\"mysql://user:pass@host:3306\""
echo "cargo run"
echo ""

# Interactive selection
echo ""
echo "Choose an option to run:"
echo "1) Default connection (root:password@localhost:3306)"
echo "2) Enter custom connection string"
echo "3) Exit"
echo ""

read -p "Enter your choice (1-3): " choice

case $choice in
    1)
        echo "Running with default connection..."
        cargo run
        ;;
    2)
        read -p "Enter your DATABASE_URL: " custom_url
        echo "Running with custom connection: $custom_url"
        DATABASE_URL="$custom_url" cargo run
        ;;
    3)
        echo "Exiting..."
        exit 0
        ;;
    *)
        echo "Invalid choice. Exiting..."
        exit 1
        ;;
esac