use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+ResourceLocators+ResourceLocationData")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.ResourceLocators", "ResourceLocationData", feature = "UnityEngine+AddressableAssets+ResourceLocators+ResourceLocationData")]
    class ResourceLocationData: __il::Il2CppObject {
        fields {
            pub m_Keys: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_InternalId: __il::Gc<__il::Il2CppString>,
            pub m_Provider: __il::Gc<__il::Il2CppString>,
            pub m_Dependencies: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_ResourceType: crate::UnityEngine::ResourceManagement::Util::SerializedType,
            pub SerializedData: __il::Gc<__il::Il2CppArray<u8>>,
            pub _Data: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(keys: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, id: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::Type>, t: __il::Gc<crate::System::Type>, dependencies: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(keys: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, id: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::Type>, t: __il::Gc<crate::System::Type>, dependencies: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_Data() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Dependencies() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_InternalId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Keys() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_Provider() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ResourceType() -> __il::Gc<crate::System::Type>;
            inst fn set_Data(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
