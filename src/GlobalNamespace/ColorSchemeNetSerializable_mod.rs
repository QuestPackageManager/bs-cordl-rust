use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSchemeNetSerializable")]
cordl_type! {
    #[il2cpp("", "ColorSchemeNetSerializable", feature = "ColorSchemeNetSerializable")]
    struct ColorSchemeNetSerializable {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
            crate::System::IEquatable_1<crate::GlobalNamespace::ColorSchemeNetSerializable>,
        }
        fields {
            pub saberAColor: crate::GlobalNamespace::ColorNoAlphaSerializable,
            pub saberBColor: crate::GlobalNamespace::ColorNoAlphaSerializable,
            pub obstaclesColor: crate::GlobalNamespace::ColorNoAlphaSerializable,
            pub environmentColor0: crate::GlobalNamespace::ColorNoAlphaSerializable,
            pub environmentColor1: crate::GlobalNamespace::ColorNoAlphaSerializable,
            pub environmentColor0Boost: crate::GlobalNamespace::ColorNoAlphaSerializable,
            pub environmentColor1Boost: crate::GlobalNamespace::ColorNoAlphaSerializable,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Equals(other: crate::GlobalNamespace::ColorSchemeNetSerializable) -> bool;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor(saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, obstaclesColor: crate::UnityEngine::Color, environmentColor0: crate::UnityEngine::Color, environmentColor1: crate::UnityEngine::Color, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color) = ".ctor";
        }
    }
}
