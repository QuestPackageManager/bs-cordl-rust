use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerSpecificSettingsNetSerializable")]
cordl_type! {
    #[il2cpp("", "PlayerSpecificSettingsNetSerializable", feature = "PlayerSpecificSettingsNetSerializable")]
    class PlayerSpecificSettingsNetSerializable: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub userId: __il::Gc<__il::Il2CppString>,
            pub userName: __il::Gc<__il::Il2CppString>,
            pub leftHanded: bool,
            pub automaticPlayerHeight: bool,
            pub playerHeight: f32,
            pub headPosToPlayerHeightOffset: f32,
            pub colorScheme: crate::GlobalNamespace::ColorSchemeNetSerializable,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            ctor fn New_0();
            ctor fn New_Il2CppString_Il2CppString__cordl_bool__cordl_bool_f32_f32_Color_Color_Color_Color_Color_Color_Color1(userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, leftHanded: bool, automaticPlayerHeight: bool, playerHeight: f32, headPosToPlayerHeightOffset: f32, saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, obstaclesColor: crate::UnityEngine::Color, environmentColor0: crate::UnityEngine::Color, environmentColor1: crate::UnityEngine::Color, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color);
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString__cordl_bool__cordl_bool_f32_f32_Color_Color_Color_Color_Color_Color_Color1(userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, leftHanded: bool, automaticPlayerHeight: bool, playerHeight: f32, headPosToPlayerHeightOffset: f32, saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, obstaclesColor: crate::UnityEngine::Color, environmentColor0: crate::UnityEngine::Color, environmentColor1: crate::UnityEngine::Color, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color) = ".ctor";
        }
    }
}
