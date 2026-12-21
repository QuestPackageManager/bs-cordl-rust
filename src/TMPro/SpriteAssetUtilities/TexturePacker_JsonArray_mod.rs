use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+SpriteAssetUtilities+TexturePacker_JsonArray")]
cordl_type! {
    #[il2cpp("TMPro.SpriteAssetUtilities", "TexturePacker_JsonArray", feature = "TMPro+SpriteAssetUtilities+TexturePacker_JsonArray")]
    class TexturePacker_JsonArray: __il::Il2CppObject {
        types {
            #[cfg(feature = "TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+Frame")]
            pub Frame = crate::TMPro::SpriteAssetUtilities::TexturePacker_JsonArray_Frame;
            #[cfg(feature = "TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+Meta")]
            pub Meta = crate::TMPro::SpriteAssetUtilities::TexturePacker_JsonArray_Meta;
            #[cfg(feature = "TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+SpriteDataObject")]
            pub SpriteDataObject = crate::TMPro::SpriteAssetUtilities::TexturePacker_JsonArray_SpriteDataObject;
            #[cfg(feature = "TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+SpriteFrame")]
            pub SpriteFrame = crate::TMPro::SpriteAssetUtilities::TexturePacker_JsonArray_SpriteFrame;
            #[cfg(feature = "TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+SpriteSize")]
            pub SpriteSize = crate::TMPro::SpriteAssetUtilities::TexturePacker_JsonArray_SpriteSize;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+Frame")]
cordl_type! {
    #[il2cpp("TMPro.SpriteAssetUtilities", "TexturePacker_JsonArray/Frame", feature = "TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+Frame")]
    struct TexturePacker_JsonArray_Frame {
        fields {
            pub filename: __il::Gc<__il::Il2CppString>,
            pub frame: crate::TMPro::SpriteAssetUtilities::TexturePacker_JsonArray_SpriteFrame,
            pub rotated: bool,
            pub trimmed: bool,
            pub spriteSourceSize: crate::TMPro::SpriteAssetUtilities::TexturePacker_JsonArray_SpriteFrame,
            pub sourceSize: crate::TMPro::SpriteAssetUtilities::TexturePacker_JsonArray_SpriteSize,
            pub pivot: crate::UnityEngine::Vector2,
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+Meta")]
cordl_type! {
    #[il2cpp("TMPro.SpriteAssetUtilities", "TexturePacker_JsonArray/Meta", feature = "TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+Meta")]
    struct TexturePacker_JsonArray_Meta {
        fields {
            pub app: __il::Gc<__il::Il2CppString>,
            pub version: __il::Gc<__il::Il2CppString>,
            pub image: __il::Gc<__il::Il2CppString>,
            pub format: __il::Gc<__il::Il2CppString>,
            pub _cordl_size: crate::TMPro::SpriteAssetUtilities::TexturePacker_JsonArray_SpriteSize,
            pub scale: f32,
            pub smartupdate: __il::Gc<__il::Il2CppString>,
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+SpriteDataObject")]
cordl_type! {
    #[il2cpp("TMPro.SpriteAssetUtilities", "TexturePacker_JsonArray/SpriteDataObject", feature = "TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+SpriteDataObject")]
    class TexturePacker_JsonArray_SpriteDataObject: __il::Il2CppObject {
        fields {
            pub frames: __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::SpriteAssetUtilities::TexturePacker_JsonArray_Frame>>,
            pub meta: crate::TMPro::SpriteAssetUtilities::TexturePacker_JsonArray_Meta,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+SpriteFrame")]
cordl_type! {
    #[il2cpp("TMPro.SpriteAssetUtilities", "TexturePacker_JsonArray/SpriteFrame", feature = "TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+SpriteFrame")]
    struct TexturePacker_JsonArray_SpriteFrame {
        fields {
            pub x: f32,
            pub y: f32,
            pub w: f32,
            pub h: f32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+SpriteSize")]
cordl_type! {
    #[il2cpp("TMPro.SpriteAssetUtilities", "TexturePacker_JsonArray/SpriteSize", feature = "TMPro+SpriteAssetUtilities+TexturePacker_JsonArray+SpriteSize")]
    struct TexturePacker_JsonArray_SpriteSize {
        fields {
            pub w: f32,
            pub h: f32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
