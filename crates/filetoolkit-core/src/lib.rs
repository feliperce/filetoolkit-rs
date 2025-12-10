pub mod error;
pub mod linecount;
pub mod split;

pub use error::Error;
pub use linecount::count_lines;
pub use split::split_file_by_parts;
