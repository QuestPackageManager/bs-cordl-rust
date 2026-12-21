use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RIPEMD160Managed")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RIPEMD160Managed", feature = "System+Security+Cryptography+RIPEMD160Managed")]
    class RIPEMD160Managed: crate::System::Security::Cryptography::RIPEMD160 {
        fields {
            pub _buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _count: i64,
            pub _stateMD160: __il::Gc<__il::Il2CppArray<u32>>,
            pub _blockDWords: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            static fn F(x: u32, y: u32, z: u32) -> u32;
            static fn G(x: u32, y: u32, z: u32) -> u32;
            static fn H(x: u32, y: u32, z: u32) -> u32;
            virtual(16) fn HashCore(rgb: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            virtual(17) fn HashFinal() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn I(x: u32, y: u32, z: u32) -> u32;
            virtual(18) fn Initialize();
            inst fn InitializeState();
            static fn J(x: u32, y: u32, z: u32) -> u32;
            static fn MDTransform(blockDWords: __il::Gc<__il::Il2CppObject>, state: __il::Gc<__il::Il2CppObject>, block: __il::Gc<__il::Il2CppObject>);
            ctor fn New();
            inst fn _EndHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _HashData(partIn: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
