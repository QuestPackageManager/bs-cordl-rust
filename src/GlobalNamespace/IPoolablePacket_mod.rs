use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IPoolablePacket")]
cordl_type! {
    #[il2cpp("", "IPoolablePacket", feature = "IPoolablePacket")]
    interface IPoolablePacket, contract = IPoolablePacket_Methods {
        methods {
            virtual(0) fn Release();
        }
    }
}
