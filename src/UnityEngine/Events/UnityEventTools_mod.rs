use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+UnityEventTools")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "UnityEventTools", feature = "UnityEngine+Events+UnityEventTools")]
    class UnityEventTools: __il::Il2CppObject {
        methods {
            static fn TidyAssemblyTypeName(assemblyTypeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
