# Ruby::Odbc::Rs

A Ruby gem used to communicate with ODBC data sources, implemented in Rust.

## Prerequisites

- Rust (Cargo)
- Clang
- unixODBC (`brew install unixodbc` on macOS, `apt-get install unixodbc-dev` on Debian/Ubuntu)

## Installation

Add this line to your application's Gemfile:

```ruby
gem 'ruby-odbc-rs'
```

And execute:

    $ bundle install

Or install it yourself as:

    $ gem install ruby-odbc-rs

## Usage

```ruby
require 'ruby/odbc/rs'

# Connect using a DSN
conn = Ruby::Odbc::Rs::Connection.connect("DSN=PostgreSQL")

# Execute a query
rows = conn.execute("SELECT * FROM my_table")

# Process results (array of arrays of strings)
rows.each do |row|
  puts row.inspect
end
```

## Contributing

Bug reports and pull requests are welcome on GitHub at https://github.com/ahammednafih/ruby-odbc-rs. This project is intended to be a safe, welcoming space for collaboration, and contributors are expected to adhere to the [code of conduct](https://github.com/ahammednafih/ruby-odbc-rs/blob/main/CODE_OF_CONDUCT.md).

## License

The gem is available as open source under the terms of the [MIT License](https://opensource.org/licenses/MIT).
