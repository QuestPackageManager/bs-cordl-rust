use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+SHA1Managed")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "SHA1Managed", feature = "System+Security+Cryptography+SHA1Managed")]
    class SHA1Managed: crate::System::Security::Cryptography::SHA1 {
        fields {
            pub _buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _count: i64,
            pub _stateSHA1: __il::Gc<__il::Il2CppArray<u32>>,
            pub _expandedBuffer: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            virtual(16) fn HashCore(rgb: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            virtual(17) fn HashFinal() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(18) fn Initialize();
            inst fn InitializeState();
            ctor fn New();
            static fn SHAExpand(x: __il::Gc<__il::Il2CppObject>);
            static fn SHATransform(expandedBuffer: __il::Gc<__il::Il2CppObject>, state: __il::Gc<__il::Il2CppObject>, block: __il::Gc<__il::Il2CppObject>);
            inst fn _EndHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _HashData(partIn: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
