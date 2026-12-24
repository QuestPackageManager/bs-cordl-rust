use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ConnectionEnd")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ConnectionEnd", feature = "Org+BouncyCastle+Crypto+Tls+ConnectionEnd")]
    class ConnectionEnd: __il::Il2CppObject, contract = ConnectionEnd_Methods {
        consts {
            client: i32 = 1i32;
            server: i32 = 0i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
