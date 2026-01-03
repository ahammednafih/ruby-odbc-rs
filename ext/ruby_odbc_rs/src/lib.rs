use magnus::{class, define_module, function, method, prelude::*, Error, IntoValue, RArray};
use odbc_api::{Environment, ConnectionOptions, Cursor, ResultSetMetadata};
use std::sync::OnceLock;

static ENV: OnceLock<Environment> = OnceLock::new();

fn get_env() -> &'static Environment {
    ENV.get_or_init(|| {
        Environment::new().expect("Failed to initialize ODBC environment")
    })
}

#[magnus::wrap(class = "Ruby::Odbc::Rs::Connection", free_immediately, size)]
struct Connection {
    inner: odbc_api::Connection<'static>,
}

impl Connection {
    fn connect(dsn: String) -> Result<Self, Error> {
        let env = get_env();
        let conn = env.connect_with_connection_string(&dsn, ConnectionOptions::default())
            .map_err(|e| Error::new(magnus::exception::runtime_error(), e.to_string()))?;

        Ok(Self { inner: conn })
    }

    fn execute(&self, sql: String) -> Result<magnus::Value, Error> {
        match self.inner.execute(&sql, ()) {
            Ok(Some(mut cursor)) => {
                // Fetch all rows using next_row iteration (Text only fallback for safe binding).

                let mut cols = cursor.num_result_cols().map_err(|e| Error::new(magnus::exception::runtime_error(), e.to_string()))? as u16;
                let result_rows = RArray::new();

                while let Some(mut row) = cursor.next_row().map_err(|e| Error::new(magnus::exception::runtime_error(), e.to_string()))? {
                    let row_ary = RArray::new();
                    for i in 1..=cols {
                        let mut buf = Vec::new();
                        // get_text API: get_text(col_index, &mut buf)
                        match row.get_text(i, &mut buf) {
                            Ok(_) => {
                                let s = String::from_utf8_lossy(&buf).into_owned();
                                row_ary.push(s.into_value())?;
                            },
                            Err(_) => row_ary.push(().into_value())?, // Or handle error?
                        }
                    }
                    result_rows.push(row_ary)?;
                }

                Ok(result_rows.into_value())
            },
            Ok(None) => Ok(().into_value()), // No result set
            Err(e) => Err(Error::new(magnus::exception::runtime_error(), e.to_string())),
        }
    }
}

#[magnus::init]
fn init() -> Result<(), Error> {
    let module = define_module("Ruby")?.define_module("Odbc")?.define_module("Rs")?;

    let class = module.define_class("Connection", class::object())?;
    class.define_singleton_method("connect", function!(Connection::connect, 1))?;
    class.define_method("execute", method!(Connection::execute, 1))?;

    Ok(())
}
