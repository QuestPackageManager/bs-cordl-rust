use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+MD2Managed")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "MD2Managed", feature = "Mono+Security+Cryptography+MD2Managed")]
    class MD2Managed: crate::Mono::Security::Cryptography::MD2 {
        fields {
            pub state: __il::Gc<__il::Il2CppArray<u8>>,
            pub checksum: __il::Gc<__il::Il2CppArray<u8>>,
            pub buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub count: i32,
            pub x: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(16) fn HashCore(array: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            virtual(17) fn HashFinal() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(18) fn Initialize();
            inst fn MD2Transform(state: __il::Gc<__il::Il2CppArray<u8>>, checksum: __il::Gc<__il::Il2CppArray<u8>>, block: __il::Gc<__il::Il2CppArray<u8>>, index: i32);
            ctor fn New();
            inst fn Padding(nLength: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor() = ".ctor";
        }
    }
}
