use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+SHA256Managed")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "SHA256Managed", feature = "System+Security+Cryptography+SHA256Managed")]
    class SHA256Managed: crate::System::Security::Cryptography::SHA256 {
        fields {
            pub _buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _count: i64,
            pub _stateSHA256: __il::Gc<__il::Il2CppArray<u32>>,
            pub _W: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            static fn Ch(x: u32, y: u32, z: u32) -> u32;
            virtual(16) fn HashCore(rgb: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            virtual(17) fn HashFinal() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(18) fn Initialize();
            inst fn InitializeState();
            static fn Maj(x: u32, y: u32, z: u32) -> u32;
            ctor fn New();
            static fn RotateRight(x: u32, n: i32) -> u32;
            static fn SHA256Expand(x: __il::Gc<__il::Il2CppObject>);
            static fn SHATransform(expandedBuffer: __il::Gc<__il::Il2CppObject>, state: __il::Gc<__il::Il2CppObject>, block: __il::Gc<__il::Il2CppObject>);
            static fn Sigma_0(x: u32) -> u32;
            static fn Sigma_1(x: u32) -> u32;
            inst fn _EndHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _HashData(partIn: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            inst fn _ctor() = ".ctor";
            static fn sigma_0(x: u32) -> u32;
            static fn sigma_1(x: u32) -> u32;
        }
    }
}
