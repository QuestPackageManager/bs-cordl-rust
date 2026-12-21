use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextInfo", feature = "UnityEngine+TextCore+Text+TextInfo")]
    class TextInfo: __il::Il2CppObject {
        fields {
            pub characterCount: i32,
            pub spriteCount: i32,
            pub spaceCount: i32,
            pub wordCount: i32,
            pub linkCount: i32,
            pub lineCount: i32,
            pub pageCount: i32,
            pub materialCount: i32,
            pub textElementInfo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextElementInfo>>,
            pub wordInfo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::WordInfo>>,
            pub linkInfo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::LinkInfo>>,
            pub lineInfo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::LineInfo>>,
            pub pageInfo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::PageInfo>>,
            pub meshInfo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::MeshInfo>>,
            pub lastTimeInCache: f64,
            pub removedFromCache: __il::Gc<crate::System::Action>,
            pub _vertexDataLayout_k__BackingField: crate::UnityEngine::TextCore::Text::VertexDataLayout,
            pub hasMultipleColors: bool,
        }
        methods {
            inst fn Clear();
            inst fn ClearLineInfo();
            inst fn ClearMeshInfo(updateMesh: bool);
            inst fn ClearPageInfo();
            static fn DistanceToLine(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3, point: crate::UnityEngine::Vector3) -> f32;
            inst fn FindIntersectingLink(position: crate::UnityEngine::Vector3, screenRect: crate::UnityEngine::Rect, inverseYAxis: bool) -> i32;
            inst fn FindNearestCharacterOnLine(position: crate::UnityEngine::Vector2, line: i32, visibleOnly: bool) -> i32;
            inst fn FindNearestLine(position: crate::UnityEngine::Vector2) -> i32;
            inst fn GetCharacterHeightFromIndex(index: i32) -> f32;
            inst fn GetCorrespondingStringIndex(index: i32) -> i32;
            inst fn GetCursorIndexFromPosition(position: crate::UnityEngine::Vector2, screenRect: crate::UnityEngine::Rect, inverseYAxis: bool) -> i32;
            virtual(4) fn GetCursorPositionFromStringIndexUsingCharacterHeight(index: i32, screenRect: crate::UnityEngine::Rect, lineHeight: f32, inverseYAxis: bool) -> crate::UnityEngine::Vector2;
            inst fn GetCursorPositionFromStringIndexUsingLineHeight(index: i32, screenRect: crate::UnityEngine::Rect, lineHeight: f32, useXAdvance: bool, inverseYAxis: bool) -> crate::UnityEngine::Vector2;
            inst fn GetLineHeight(lineNumber: i32) -> f32;
            inst fn GetLineHeightFromCharacterIndex(index: i32) -> f32;
            inst fn GetLineInfoFromCharacterIndex(index: i32) -> crate::UnityEngine::TextCore::Text::LineInfo;
            inst fn GetLineNumber(index: i32) -> i32;
            inst fn IndexOf(value: char, startIndex: i32) -> i32;
            inst fn LastIndexOf(value: char, startIndex: i32) -> i32;
            inst fn LineDownCharacterPosition(originalPos: i32) -> i32;
            inst fn LineUpCharacterPosition(originalPos: i32) -> i32;
            ctor fn New(vertexDataLayout: crate::UnityEngine::TextCore::Text::VertexDataLayout);
            static fn PointIntersectRectangle(m: crate::UnityEngine::Vector3, a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3, c: crate::UnityEngine::Vector3, d: crate::UnityEngine::Vector3) -> bool;
            inst fn RemoveFromCache();
            static fn Resize_ByRefMut_i32_0<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, _cordl_size: i32) = "Resize";
            static fn Resize__cordl_bool1<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, _cordl_size: i32, isBlockAllocated: bool) = "Resize";
            inst fn Substring(startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(vertexDataLayout: crate::UnityEngine::TextCore::Text::VertexDataLayout) = ".ctor";
            inst fn get_vertexDataLayout() -> crate::UnityEngine::TextCore::Text::VertexDataLayout;
            inst fn set_vertexDataLayout(value: crate::UnityEngine::TextCore::Text::VertexDataLayout);
        }
    }
}
