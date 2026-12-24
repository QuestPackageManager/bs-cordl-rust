use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NullableScriptableObjectInstaller")]
cordl_type! {
    #[il2cpp("", "NullableScriptableObjectInstaller", feature = "NullableScriptableObjectInstaller")]
    class NullableScriptableObjectInstaller: crate::Zenject::ScriptableObjectInstaller, marker = UnityObject {
        fields {
            pub _installer: __il::Gc<crate::Zenject::ScriptableObjectInstaller>,
        }
        methods {
            virtual(6) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
