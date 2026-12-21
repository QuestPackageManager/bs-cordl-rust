use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AssetFileNameExtensionAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "AssetFileNameExtensionAttribute", feature = "UnityEngine+AssetFileNameExtensionAttribute")]
    class AssetFileNameExtensionAttribute: crate::System::Attribute {
        fields {
            pub _preferredExtension_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _otherExtensions_k__BackingField: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New(preferredExtension: __il::Gc<__il::Il2CppString>, otherExtensions: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(preferredExtension: __il::Gc<__il::Il2CppString>, otherExtensions: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
