use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextAsset", feature = "UnityEngine+TextCore+Text+TextAsset")]
    class TextAsset: crate::UnityEngine::ScriptableObject, contract = TextAsset_Methods, marker = UnityObject {
        fields {
            pub m_Version: __il::Gc<__il::Il2CppString>,
            pub m_EntityId: crate::UnityEngine::EntityId,
            pub m_InstanceID: i32,
            pub m_HashCode: i32,
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub m_MaterialHashCode: i32,
        }
        methods {
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn _ctor() = ".ctor";
            inst fn get_entityId() -> crate::UnityEngine::EntityId;
            inst fn get_hashCode() -> i32;
            inst fn get_instanceID() -> i32;
            inst fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_materialHashCode() -> i32;
            inst fn get_version() -> __il::Gc<__il::Il2CppString>;
            inst fn set_hashCode(value: i32);
            inst fn set_material(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_materialHashCode(value: i32);
            inst fn set_version(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
