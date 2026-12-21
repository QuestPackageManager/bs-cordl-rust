use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+AvatarData")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "AvatarData", feature = "BeatSaber+BeatAvatarSDK+AvatarData")]
    class AvatarData: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>>,
        }
        fields {
            pub _headTopId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _glassesId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _facialHairId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _handsId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _clothesId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _eyesId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _mouthId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _headTopPrimaryColor_k__BackingField: crate::UnityEngine::Color,
            pub _headTopSecondaryColor_k__BackingField: crate::UnityEngine::Color,
            pub _glassesColor_k__BackingField: crate::UnityEngine::Color,
            pub _facialHairColor_k__BackingField: crate::UnityEngine::Color,
            pub _handsColor_k__BackingField: crate::UnityEngine::Color,
            pub _clothesPrimaryColor_k__BackingField: crate::UnityEngine::Color,
            pub _clothesSecondaryColor_k__BackingField: crate::UnityEngine::Color,
            pub _clothesDetailColor_k__BackingField: crate::UnityEngine::Color,
            pub _skinColorId_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Clone() -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>;
            inst fn Equals_AvatarData0(other: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_Il2CppString_Color_Color_Il2CppString_Color_Il2CppString_Color_Il2CppString_Color_Il2CppString_Color_Color_Color_Il2CppString_Il2CppString_Il2CppString1(headTopId: __il::Gc<__il::Il2CppString>, headTopPrimaryColor: crate::UnityEngine::Color, headTopSecondaryColor: crate::UnityEngine::Color, glassesId: __il::Gc<__il::Il2CppString>, glassesColor: crate::UnityEngine::Color, facialHairId: __il::Gc<__il::Il2CppString>, facialHairColor: crate::UnityEngine::Color, handsId: __il::Gc<__il::Il2CppString>, handsColor: crate::UnityEngine::Color, clothesId: __il::Gc<__il::Il2CppString>, clothesPrimaryColor: crate::UnityEngine::Color, clothesSecondaryColor: crate::UnityEngine::Color, clothesDetailColor: crate::UnityEngine::Color, skinColorId: __il::Gc<__il::Il2CppString>, eyesId: __il::Gc<__il::Il2CppString>, mouthId: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Color_Color_Il2CppString_Color_Il2CppString_Color_Il2CppString_Color_Il2CppString_Color_Color_Color_Il2CppString_Il2CppString_Il2CppString1(headTopId: __il::Gc<__il::Il2CppString>, headTopPrimaryColor: crate::UnityEngine::Color, headTopSecondaryColor: crate::UnityEngine::Color, glassesId: __il::Gc<__il::Il2CppString>, glassesColor: crate::UnityEngine::Color, facialHairId: __il::Gc<__il::Il2CppString>, facialHairColor: crate::UnityEngine::Color, handsId: __il::Gc<__il::Il2CppString>, handsColor: crate::UnityEngine::Color, clothesId: __il::Gc<__il::Il2CppString>, clothesPrimaryColor: crate::UnityEngine::Color, clothesSecondaryColor: crate::UnityEngine::Color, clothesDetailColor: crate::UnityEngine::Color, skinColorId: __il::Gc<__il::Il2CppString>, eyesId: __il::Gc<__il::Il2CppString>, mouthId: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_clothesDetailColor() -> crate::UnityEngine::Color;
            inst fn get_clothesId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_clothesPrimaryColor() -> crate::UnityEngine::Color;
            inst fn get_clothesSecondaryColor() -> crate::UnityEngine::Color;
            inst fn get_eyesId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_facialHairColor() -> crate::UnityEngine::Color;
            inst fn get_facialHairId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_glassesColor() -> crate::UnityEngine::Color;
            inst fn get_glassesId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_handsColor() -> crate::UnityEngine::Color;
            inst fn get_handsId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_headTopId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_headTopPrimaryColor() -> crate::UnityEngine::Color;
            inst fn get_headTopSecondaryColor() -> crate::UnityEngine::Color;
            inst fn get_mouthId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_skinColorId() -> __il::Gc<__il::Il2CppString>;
            inst fn set_clothesDetailColor(value: crate::UnityEngine::Color);
            inst fn set_clothesId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_clothesPrimaryColor(value: crate::UnityEngine::Color);
            inst fn set_clothesSecondaryColor(value: crate::UnityEngine::Color);
            inst fn set_eyesId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_facialHairColor(value: crate::UnityEngine::Color);
            inst fn set_facialHairId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_glassesColor(value: crate::UnityEngine::Color);
            inst fn set_glassesId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_handsColor(value: crate::UnityEngine::Color);
            inst fn set_handsId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_headTopId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_headTopPrimaryColor(value: crate::UnityEngine::Color);
            inst fn set_headTopSecondaryColor(value: crate::UnityEngine::Color);
            inst fn set_mouthId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_skinColorId(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
