use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+MD2")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "MD2", feature = "Mono+Security+Cryptography+MD2")]
    class MD2: crate::System::Security::Cryptography::HashAlgorithm, contract = MD2_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::Mono::Security::Cryptography::MD2>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
