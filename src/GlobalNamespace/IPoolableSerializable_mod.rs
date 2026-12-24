use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IPoolableSerializable")]
cordl_type! {
    #[il2cpp("", "IPoolableSerializable", feature = "IPoolableSerializable")]
    interface IPoolableSerializable, contract = IPoolableSerializable_Methods {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
        }
        methods {
            virtual(1) fn Release();
            virtual(0) fn Retain();
        }
    }
}
