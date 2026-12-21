use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+Utility+AssemblyUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.Utility", "AssemblyUtility", feature = "UnityEngine+AddressableAssets+Utility+AssemblyUtility")]
    class AssemblyUtility: __il::Il2CppObject {
        methods {
            static fn GetAssemblies() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Reflection::Assembly>>>;
        }
    }
}
