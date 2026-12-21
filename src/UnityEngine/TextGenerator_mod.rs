use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextGenerator")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextGenerator", feature = "UnityEngine+TextGenerator")]
    class TextGenerator: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_LastString: __il::Gc<__il::Il2CppString>,
            pub m_LastSettings: crate::UnityEngine::TextGenerationSettings,
            pub m_HasGenerated: bool,
            pub m_LastValid: crate::UnityEngine::TextGenerationError,
            pub m_Verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>,
            pub m_Characters: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UICharInfo>>,
            pub m_Lines: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UILineInfo>>,
            pub m_CachedVerts: bool,
            pub m_CachedCharacters: bool,
            pub m_CachedLines: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+TextGenerator+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::TextGenerator_BindingsMarshaller;
        }
        methods {
            virtual(1) fn Finalize();
            inst fn GetCharacters(characters: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UICharInfo>>);
            inst fn GetCharactersInternal(characters: __il::Gc<__il::Il2CppObject>);
            static fn GetCharactersInternal_Injected(_unity_self: crate::System::IntPtr, characters: __il::Gc<__il::Il2CppObject>);
            inst fn GetLines(lines: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UILineInfo>>);
            inst fn GetLinesInternal(lines: __il::Gc<__il::Il2CppObject>);
            static fn GetLinesInternal_Injected(_unity_self: crate::System::IntPtr, lines: __il::Gc<__il::Il2CppObject>);
            inst fn GetPreferredHeight(str: __il::Gc<__il::Il2CppString>, settings: crate::UnityEngine::TextGenerationSettings) -> f32;
            inst fn GetPreferredWidth(str: __il::Gc<__il::Il2CppString>, settings: crate::UnityEngine::TextGenerationSettings) -> f32;
            inst fn GetVertices(vertices: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>);
            inst fn GetVerticesInternal(vertices: __il::Gc<__il::Il2CppObject>);
            static fn GetVerticesInternal_Injected(_unity_self: crate::System::IntPtr, vertices: __il::Gc<__il::Il2CppObject>);
            static fn Internal_Create() -> crate::System::IntPtr;
            static fn Internal_Destroy(ptr: crate::System::IntPtr);
            inst fn Invalidate();
            ctor fn New_0();
            ctor fn New_i32_1(initialCapacity: i32);
            inst fn Populate(str: __il::Gc<__il::Il2CppString>, settings: crate::UnityEngine::TextGenerationSettings) -> bool;
            inst fn PopulateAlways(str: __il::Gc<__il::Il2CppString>, settings: crate::UnityEngine::TextGenerationSettings) -> crate::UnityEngine::TextGenerationError;
            inst fn PopulateWithError(str: __il::Gc<__il::Il2CppString>, settings: crate::UnityEngine::TextGenerationSettings) -> crate::UnityEngine::TextGenerationError;
            inst fn PopulateWithErrors(str: __il::Gc<__il::Il2CppString>, settings: crate::UnityEngine::TextGenerationSettings, context: __il::Gc<crate::UnityEngine::GameObject>) -> bool;
            static fn Populate_Internal_Injected(_unity_self: crate::System::IntPtr, str: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, font: crate::System::IntPtr, color: __il::ByRef<crate::UnityEngine::Color>, fontSize: i32, scaleFactor: f32, lineSpacing: f32, style: crate::UnityEngine::FontStyle, richText: bool, resizeTextForBestFit: bool, resizeTextMinSize: i32, resizeTextMaxSize: i32, verticalOverFlow: i32, horizontalOverflow: i32, updateBounds: bool, anchor: crate::UnityEngine::TextAnchor, extentsX: f32, extentsY: f32, pivotX: f32, pivotY: f32, generateOutOfBounds: bool, alignByGeometry: bool, error: __il::ByRefMut<u32>) -> bool;
            inst fn Populate_Internal_VerticalWrapMode_HorizontalWrapMode_Vector2_Vector2__cordl_bool__cordl_bool_ByRefMut1(str: __il::Gc<__il::Il2CppString>, font: __il::Gc<crate::UnityEngine::Font>, color: crate::UnityEngine::Color, fontSize: i32, scaleFactor: f32, lineSpacing: f32, style: crate::UnityEngine::FontStyle, richText: bool, resizeTextForBestFit: bool, resizeTextMinSize: i32, resizeTextMaxSize: i32, verticalOverFlow: crate::UnityEngine::VerticalWrapMode, horizontalOverflow: crate::UnityEngine::HorizontalWrapMode, updateBounds: bool, anchor: crate::UnityEngine::TextAnchor, extents: crate::UnityEngine::Vector2, pivot: crate::UnityEngine::Vector2, generateOutOfBounds: bool, alignByGeometry: bool, error: __il::ByRefMut<crate::UnityEngine::TextGenerationError>) -> bool = "Populate_Internal";
            inst fn Populate_Internal_i32_i32_f32_f32_f32_f32__cordl_bool__cordl_bool_ByRefMut0(str: __il::Gc<__il::Il2CppString>, font: __il::Gc<crate::UnityEngine::Font>, color: crate::UnityEngine::Color, fontSize: i32, scaleFactor: f32, lineSpacing: f32, style: crate::UnityEngine::FontStyle, richText: bool, resizeTextForBestFit: bool, resizeTextMinSize: i32, resizeTextMaxSize: i32, verticalOverFlow: i32, horizontalOverflow: i32, updateBounds: bool, anchor: crate::UnityEngine::TextAnchor, extentsX: f32, extentsY: f32, pivotX: f32, pivotY: f32, generateOutOfBounds: bool, alignByGeometry: bool, error: __il::ByRefMut<u32>) -> bool = "Populate_Internal";
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn ValidatedSettings(settings: crate::UnityEngine::TextGenerationSettings) -> crate::UnityEngine::TextGenerationSettings;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(initialCapacity: i32) = ".ctor";
            inst fn get_characterCount() -> i32;
            inst fn get_characterCountVisible() -> i32;
            static fn get_characterCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_characters() -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::UICharInfo>>;
            inst fn get_lineCount() -> i32;
            static fn get_lineCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_lines() -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::UILineInfo>>;
            inst fn get_rectExtents() -> crate::UnityEngine::Rect;
            static fn get_rectExtents_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Rect>);
            inst fn get_verts() -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::UIVertex>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextGenerator+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextGenerator/BindingsMarshaller", feature = "UnityEngine+TextGenerator+BindingsMarshaller")]
    class TextGenerator_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(textGenerator: __il::Gc<crate::UnityEngine::TextGenerator>) -> crate::System::IntPtr;
        }
    }
}
