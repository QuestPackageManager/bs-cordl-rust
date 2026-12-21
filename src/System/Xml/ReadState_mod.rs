use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+ReadState")]
cordl_type! {
    #[il2cpp("System.Xml", "ReadState")]
    enum ReadState: i32 {
        Closed = 4i32,
        EndOfFile = 3i32,
        Error = 2i32,
        Initial = 0i32,
        Interactive = 1i32,
    }
}
