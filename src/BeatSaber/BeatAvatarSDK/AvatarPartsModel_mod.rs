use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+AvatarPartsModel")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "AvatarPartsModel", feature = "BeatSaber+BeatAvatarSDK+AvatarPartsModel")]
    class AvatarPartsModel: __il::Il2CppObject {
        fields {
            pub _headTopCollection_k__BackingField: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>,
            pub _eyesCollection_k__BackingField: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarSpritePartSO>>>,
            pub _mouthCollection_k__BackingField: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarSpritePartSO>>>,
            pub _glassesCollection_k__BackingField: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>,
            pub _facialHairCollection_k__BackingField: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>,
            pub _handsCollection_k__BackingField: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>,
            pub _clothesCollection_k__BackingField: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>,
            pub _skinColors_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::SkinColorSO>>>,
            pub _indexById: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
        }
        methods {
            inst fn GetColorIndexById(id: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetRandomColor() -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::SkinColorSO>;
            inst fn GetSkinColorById(id: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::SkinColorSO>;
            ctor fn New(avatarPartData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartsModelSO>, skinColorSet: __il::Gc<crate::BeatSaber::BeatAvatarSDK::SkinColorSetSO>);
            inst fn _ctor(avatarPartData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartsModelSO>, skinColorSet: __il::Gc<crate::BeatSaber::BeatAvatarSDK::SkinColorSetSO>) = ".ctor";
            inst fn get_clothesCollection() -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>;
            inst fn get_eyesCollection() -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarSpritePartSO>>>;
            inst fn get_facialHairCollection() -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>;
            inst fn get_glassesCollection() -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>;
            inst fn get_handsCollection() -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>;
            inst fn get_headTopCollection() -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarMeshPartSO>>>;
            inst fn get_mouthCollection() -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarSpritePartSO>>>;
            inst fn get_skinColors() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::SkinColorSO>>>;
        }
    }
}
