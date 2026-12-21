use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RpcPool")]
cordl_type! {
    #[il2cpp("", "RpcPool", feature = "RpcPool")]
    class RpcPool: __il::Il2CppObject {
        methods {
            static fn Fill<T>();
            static fn Obtain<T>() -> T;
            static fn Release(t: __il::Gc<crate::GlobalNamespace::IRemoteProcedureCall>);
        }
    }
}
