use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceLocations+ResourceLocationBase"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceLocations", "ResourceLocationBase", feature = "UnityEngine+ResourceManagement+ResourceLocations+ResourceLocationBase")]
    class ResourceLocationBase: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation,
        }
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Id: __il::Gc<__il::Il2CppString>,
            pub m_ProviderId: __il::Gc<__il::Il2CppString>,
            pub m_Data: __il::Gc<__il::Il2CppObject>,
            pub m_DependencyHashCode: i32,
            pub m_HashCode: i32,
            pub m_Type: __il::Gc<crate::System::Type>,
            pub m_Dependencies: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>,
            pub m_PrimaryKey: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn ComputeDependencyHash();
            inst fn Hash(t: __il::Gc<crate::System::Type>) -> i32;
            ctor fn New(name: __il::Gc<__il::Il2CppString>, id: __il::Gc<__il::Il2CppString>, providerId: __il::Gc<__il::Il2CppString>, t: __il::Gc<crate::System::Type>, dependencies: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, id: __il::Gc<__il::Il2CppString>, providerId: __il::Gc<__il::Il2CppString>, t: __il::Gc<crate::System::Type>, dependencies: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>) = ".ctor";
            inst fn get_Data() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Dependencies() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>;
            inst fn get_DependencyHashCode() -> i32;
            inst fn get_HasDependencies() -> bool;
            inst fn get_InternalId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PrimaryKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ProviderId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ResourceType() -> __il::Gc<crate::System::Type>;
            inst fn set_Data(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_PrimaryKey(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
