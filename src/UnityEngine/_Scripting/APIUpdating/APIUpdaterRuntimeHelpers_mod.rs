use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+_Scripting+APIUpdating+APIUpdaterRuntimeHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine._Scripting.APIUpdating", "APIUpdaterRuntimeHelpers", feature = "UnityEngine+_Scripting+APIUpdating+APIUpdaterRuntimeHelpers")]
    class APIUpdaterRuntimeHelpers: __il::Il2CppObject {
        methods {
            static fn GetMovedFromAttributeDataForType(sourceType: __il::Gc<crate::System::Type>, assembly: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, nsp: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, klass: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn GetObsoleteTypeRedirection(sourceType: __il::Gc<crate::System::Type>, assemblyName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, nsp: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, className: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
        }
    }
}
