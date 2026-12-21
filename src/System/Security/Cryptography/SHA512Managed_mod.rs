use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+SHA512Managed")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "SHA512Managed", feature = "System+Security+Cryptography+SHA512Managed")]
    class SHA512Managed: crate::System::Security::Cryptography::SHA512 {
        fields {
            pub _buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _count: u64,
            pub _stateSHA512: __il::Gc<__il::Il2CppArray<u64>>,
            pub _W: __il::Gc<__il::Il2CppArray<u64>>,
        }
        methods {
            static fn Ch(x: u64, y: u64, z: u64) -> u64;
            virtual(16) fn HashCore(rgb: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            virtual(17) fn HashFinal() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(18) fn Initialize();
            inst fn InitializeState();
            static fn Maj(x: u64, y: u64, z: u64) -> u64;
            ctor fn New();
            static fn RotateRight(x: u64, n: i32) -> u64;
            static fn SHA512Expand(x: __il::Gc<__il::Il2CppObject>);
            static fn SHATransform(expandedBuffer: __il::Gc<__il::Il2CppObject>, state: __il::Gc<__il::Il2CppObject>, block: __il::Gc<__il::Il2CppObject>);
            static fn Sigma_0(x: u64) -> u64;
            static fn Sigma_1(x: u64) -> u64;
            inst fn _EndHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _HashData(partIn: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            inst fn _ctor() = ".ctor";
            static fn sigma_0(x: u64) -> u64;
            static fn sigma_1(x: u64) -> u64;
        }
    }
}
