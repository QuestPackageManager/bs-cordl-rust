use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlStreamChars")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlStreamChars", feature = "System+Data+SqlTypes+SqlStreamChars")]
    class SqlStreamChars: __il::Il2CppObject, contract = SqlStreamChars_Methods {
        methods {
            abstract(6) fn Read(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) -> i32;
            abstract(7) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            abstract(4) fn get_Length() -> i64;
            abstract(5) fn get_Position() -> i64;
        }
    }
}
