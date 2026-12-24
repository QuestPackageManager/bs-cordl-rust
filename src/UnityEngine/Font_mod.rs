use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Font")]
cordl_type! {
    #[il2cpp("UnityEngine", "Font", feature = "UnityEngine+Font")]
    class Font: crate::UnityEngine::Object, marker = UnityObject {
        fields {
            pub m_FontTextureRebuildCallback: __il::Gc<crate::UnityEngine::Font_FontTextureRebuildCallback>,
        }
        types {
            #[cfg(feature = "UnityEngine+Font+FontTextureRebuildCallback")]
            pub FontTextureRebuildCallback = crate::UnityEngine::Font_FontTextureRebuildCallback;
        }
        methods {
            static fn CreateDynamicFontFromOSFont_Il2CppArray1(fontnames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, _cordl_size: i32) -> __il::Gc<crate::UnityEngine::Font> = "CreateDynamicFontFromOSFont";
            static fn CreateDynamicFontFromOSFont_Il2CppString0(fontname: __il::Gc<__il::Il2CppString>, _cordl_size: i32) -> __il::Gc<crate::UnityEngine::Font> = "CreateDynamicFontFromOSFont";
            inst fn GetCharacterInfo_Il2CppChar_ByRefMut2(ch: __il::Il2CppChar, info: __il::ByRefMut<crate::UnityEngine::CharacterInfo>) -> bool = "GetCharacterInfo";
            static fn GetCharacterInfo_Injected(_unity_self: crate::System::IntPtr, ch: __il::Il2CppChar, info: __il::ByRefMut<crate::UnityEngine::CharacterInfo>, _cordl_size: i32, style: crate::UnityEngine::FontStyle) -> bool;
            inst fn GetCharacterInfo_i32_1(ch: __il::Il2CppChar, info: __il::ByRefMut<crate::UnityEngine::CharacterInfo>, _cordl_size: i32) -> bool = "GetCharacterInfo";
            inst fn GetCharacterInfo_i32_FontStyle0(ch: __il::Il2CppChar, info: __il::ByRefMut<crate::UnityEngine::CharacterInfo>, _cordl_size: i32, style: crate::UnityEngine::FontStyle) -> bool = "GetCharacterInfo";
            static fn GetDefault() -> __il::Gc<crate::UnityEngine::Font>;
            static fn GetDefault_Injected() -> crate::System::IntPtr;
            static fn GetMaxVertsForString(str: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetOSFallbacks() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetOSInstalledFontNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetPathsToOSFonts() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn HasCharacter_Il2CppChar0(c: __il::Il2CppChar) -> bool = "HasCharacter";
            static fn HasCharacter_Injected(_unity_self: crate::System::IntPtr, c: i32) -> bool;
            inst fn HasCharacter_i32_1(c: i32) -> bool = "HasCharacter";
            static fn Internal_CreateDynamicFont(_cordl_self: __il::Gc<crate::UnityEngine::Font>, _names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, _cordl_size: i32);
            static fn Internal_CreateFont(_cordl_self: __il::Gc<crate::UnityEngine::Font>, name: __il::Gc<__il::Il2CppString>);
            static fn Internal_CreateFontFromPath(_cordl_self: __il::Gc<crate::UnityEngine::Font>, fontPath: __il::Gc<__il::Il2CppString>);
            static fn Internal_CreateFontFromPath_Injected(_cordl_self: __il::Gc<crate::UnityEngine::Font>, fontPath: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn Internal_CreateFont_Injected(_cordl_self: __il::Gc<crate::UnityEngine::Font>, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn InvokeTextureRebuilt_Internal(font: __il::Gc<crate::UnityEngine::Font>);
            static fn IsFontSmoothingEnabled() -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppArray_i32_2(names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, _cordl_size: i32);
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            inst fn RequestCharactersInTexture_Il2CppString2(characters: __il::Gc<__il::Il2CppString>) = "RequestCharactersInTexture";
            static fn RequestCharactersInTexture_Injected(_unity_self: crate::System::IntPtr, characters: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, _cordl_size: i32, style: crate::UnityEngine::FontStyle);
            inst fn RequestCharactersInTexture_i32_1(characters: __il::Gc<__il::Il2CppString>, _cordl_size: i32) = "RequestCharactersInTexture";
            inst fn RequestCharactersInTexture_i32_FontStyle0(characters: __il::Gc<__il::Il2CppString>, _cordl_size: i32, style: crate::UnityEngine::FontStyle) = "RequestCharactersInTexture";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray_i32_2(names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, _cordl_size: i32) = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn add_m_FontTextureRebuildCallback(value: __il::Gc<crate::UnityEngine::Font_FontTextureRebuildCallback>);
            static fn add_textureRebuilt(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Font>>>);
            inst fn get_ascent() -> i32;
            static fn get_ascent_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_characterInfo() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::CharacterInfo>>;
            static fn get_characterInfo_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn get_dynamic() -> bool;
            static fn get_dynamic_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_fontNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn get_fontNames_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_fontSize() -> i32;
            static fn get_fontSize_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_lineHeight() -> i32;
            static fn get_lineHeight_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_material_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_textureRebuildCallback() -> __il::Gc<crate::UnityEngine::Font_FontTextureRebuildCallback>;
            inst fn remove_m_FontTextureRebuildCallback(value: __il::Gc<crate::UnityEngine::Font_FontTextureRebuildCallback>);
            static fn remove_textureRebuilt(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Font>>>);
            inst fn set_characterInfo(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::CharacterInfo>>);
            static fn set_characterInfo_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_fontNames(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            static fn set_fontNames_Injected(_unity_self: crate::System::IntPtr, value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn set_material(value: __il::Gc<crate::UnityEngine::Material>);
            static fn set_material_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_textureRebuildCallback(value: __il::Gc<crate::UnityEngine::Font_FontTextureRebuildCallback>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Font+FontTextureRebuildCallback")]
cordl_type! {
    #[il2cpp("UnityEngine", "Font/FontTextureRebuildCallback", feature = "UnityEngine+Font+FontTextureRebuildCallback")]
    class Font_FontTextureRebuildCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
