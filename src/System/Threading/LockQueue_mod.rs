use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+LockQueue")]
cordl_type! {
    #[il2cpp("System.Threading", "LockQueue", feature = "System+Threading+LockQueue")]
    class LockQueue: __il::Il2CppObject {
        fields {
            pub rwlock: __il::Gc<crate::System::Threading::ReaderWriterLock>,
            pub lockCount: i32,
        }
        methods {
            ctor fn New(rwlock: __il::Gc<crate::System::Threading::ReaderWriterLock>);
            inst fn Pulse();
            inst fn Wait(timeout: i32) -> bool;
            inst fn _ctor(rwlock: __il::Gc<crate::System::Threading::ReaderWriterLock>) = ".ctor";
            inst fn get_IsEmpty() -> bool;
        }
    }
}
