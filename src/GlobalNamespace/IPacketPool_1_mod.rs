use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IPacketPool_1")]
cordl_type! {
    #[il2cpp("", "IPacketPool`1", feature = "IPacketPool_1")]
    interface IPacketPool_1<T>, contract = IPacketPool_1_Methods {
        implements {
            crate::GlobalNamespace::IPacketPool,
        }
        methods {
            virtual(0) fn Obtain() -> T;
            virtual(1) fn Release(t: T);
        }
    }
}
