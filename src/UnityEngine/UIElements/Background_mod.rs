use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Background")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Background", feature = "UnityEngine+UIElements+Background")]
    struct Background {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::Background>,
        }
        fields {
            pub m_Texture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_Sprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub m_RenderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub m_VectorImage: __il::Gc<crate::UnityEngine::UIElements::VectorImage>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Background+PropertyBag")]
            pub PropertyBag = crate::UnityEngine::UIElements::Background_PropertyBag;
        }
        methods {
            inst fn Equals_Background0(other: crate::UnityEngine::UIElements::Background) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn FromObject(obj: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::UIElements::Background;
            static fn FromRenderTexture(rt: __il::Gc<crate::UnityEngine::RenderTexture>) -> crate::UnityEngine::UIElements::Background;
            static fn FromSprite(s: __il::Gc<crate::UnityEngine::Sprite>) -> crate::UnityEngine::UIElements::Background;
            static fn FromTexture2D(t: __il::Gc<crate::UnityEngine::Texture2D>) -> crate::UnityEngine::UIElements::Background;
            static fn FromVectorImage(vi: __il::Gc<crate::UnityEngine::UIElements::VectorImage>) -> crate::UnityEngine::UIElements::Background;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsEmpty() -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_renderTexture() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn get_sprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_texture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn get_vectorImage() -> __il::Gc<crate::UnityEngine::UIElements::VectorImage>;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::Background, rhs: crate::UnityEngine::UIElements::Background) -> bool;
            static fn op_Implicit(v: __il::Gc<crate::UnityEngine::Texture2D>) -> crate::UnityEngine::UIElements::Background;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::Background, rhs: crate::UnityEngine::UIElements::Background) -> bool;
            inst fn set_renderTexture(value: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn set_sprite(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_texture(value: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn set_vectorImage(value: __il::Gc<crate::UnityEngine::UIElements::VectorImage>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Background+PropertyBag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Background/PropertyBag", feature = "UnityEngine+UIElements+Background+PropertyBag")]
    class Background_PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::UIElements::Background> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Background+PropertyBag+RenderTextureProperty")]
            pub RenderTextureProperty = crate::UnityEngine::UIElements::Background_PropertyBag_RenderTextureProperty;
            #[cfg(feature = "UnityEngine+UIElements+Background+PropertyBag+SpriteProperty")]
            pub SpriteProperty = crate::UnityEngine::UIElements::Background_PropertyBag_SpriteProperty;
            #[cfg(feature = "UnityEngine+UIElements+Background+PropertyBag+TextureProperty")]
            pub TextureProperty = crate::UnityEngine::UIElements::Background_PropertyBag_TextureProperty;
            #[cfg(feature = "UnityEngine+UIElements+Background+PropertyBag+VectorImageProperty")]
            pub VectorImageProperty = crate::UnityEngine::UIElements::Background_PropertyBag_VectorImageProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Background+PropertyBag+RenderTextureProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Background/PropertyBag/RenderTextureProperty", feature = "UnityEngine+UIElements+Background+PropertyBag+RenderTextureProperty")]
    class Background_PropertyBag_RenderTextureProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Background, __il::Gc<crate::UnityEngine::RenderTexture>> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Background>) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Background>, value: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Background+PropertyBag+SpriteProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Background/PropertyBag/SpriteProperty", feature = "UnityEngine+UIElements+Background+PropertyBag+SpriteProperty")]
    class Background_PropertyBag_SpriteProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Background, __il::Gc<crate::UnityEngine::Sprite>> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Background>) -> __il::Gc<crate::UnityEngine::Sprite>;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Background>, value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Background+PropertyBag+TextureProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Background/PropertyBag/TextureProperty", feature = "UnityEngine+UIElements+Background+PropertyBag+TextureProperty")]
    class Background_PropertyBag_TextureProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Background, __il::Gc<crate::UnityEngine::Texture2D>> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Background>) -> __il::Gc<crate::UnityEngine::Texture2D>;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Background>, value: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Background+PropertyBag+VectorImageProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Background/PropertyBag/VectorImageProperty", feature = "UnityEngine+UIElements+Background+PropertyBag+VectorImageProperty")]
    class Background_PropertyBag_VectorImageProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::UIElements::Background, __il::Gc<crate::UnityEngine::UIElements::VectorImage>> {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Background>) -> __il::Gc<crate::UnityEngine::UIElements::VectorImage>;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::UIElements::Background>, value: __il::Gc<crate::UnityEngine::UIElements::VectorImage>);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
