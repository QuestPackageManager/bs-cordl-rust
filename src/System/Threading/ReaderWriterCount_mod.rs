use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ReaderWriterCount")]
cordl_type! {
    #[il2cpp("System.Threading", "ReaderWriterCount", feature = "System+Threading+ReaderWriterCount")]
    class ReaderWriterCount: __il::Il2CppObject {
        fields {
            pub lockID: i64,
            pub readercount: i32,
            pub writercount: i32,
            pub upgradecount: i32,
            pub next: __il::Gc<crate::System::Threading::ReaderWriterCount>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
