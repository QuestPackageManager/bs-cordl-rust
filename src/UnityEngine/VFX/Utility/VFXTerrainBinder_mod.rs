use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXTerrainBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXTerrainBinder", feature = "UnityEngine+VFX+Utility+VFXTerrainBinder")]
    class VFXTerrainBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub m_Property: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Terrain: __il::Gc<crate::UnityEngine::Terrain>,
            pub Terrain_Bounds_center: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Terrain_Bounds_size: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Terrain_HeightMap: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Terrain_Height: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(7) fn OnEnable();
            inst fn OnValidate();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn UpdateSubProperties();
            inst fn _ctor() = ".ctor";
            inst fn get_Property() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Property(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
