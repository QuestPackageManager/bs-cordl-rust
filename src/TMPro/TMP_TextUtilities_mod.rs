use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_TextUtilities")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_TextUtilities", feature = "TMPro+TMP_TextUtilities")]
    class TMP_TextUtilities: __il::Il2CppObject {
        consts {
            k_lookupStringL: &'static str = "-------------------------------- !-#$%&-()*+,-./0123456789:;<=>?@abcdefghijklmnopqrstuvwxyz[-]^_`abcdefghijklmnopqrstuvwxyz{|}~-";
            k_lookupStringU: &'static str = "-------------------------------- !-#$%&-()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[-]^_`ABCDEFGHIJKLMNOPQRSTUVWXYZ{|}~-";
        }
        types {
            #[cfg(feature = "TMPro+TMP_TextUtilities+LineSegment")]
            pub LineSegment = crate::TMPro::TMP_TextUtilities_LineSegment;
        }
        methods {
            static fn DistanceToLine(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3, point: crate::UnityEngine::Vector3) -> f32;
            static fn FindIntersectingCharacter(text: __il::Gc<crate::TMPro::TMP_Text>, position: crate::UnityEngine::Vector3, camera: __il::Gc<crate::UnityEngine::Camera>, visibleOnly: bool) -> i32;
            static fn FindIntersectingLine(text: __il::Gc<crate::TMPro::TMP_Text>, position: crate::UnityEngine::Vector3, camera: __il::Gc<crate::UnityEngine::Camera>) -> i32;
            static fn FindIntersectingLink(text: __il::Gc<crate::TMPro::TMP_Text>, position: crate::UnityEngine::Vector3, camera: __il::Gc<crate::UnityEngine::Camera>) -> i32;
            static fn FindIntersectingWord(text: __il::Gc<crate::TMPro::TMP_Text>, position: crate::UnityEngine::Vector3, camera: __il::Gc<crate::UnityEngine::Camera>) -> i32;
            static fn FindNearestCharacter(text: __il::Gc<crate::TMPro::TMP_Text>, position: crate::UnityEngine::Vector3, camera: __il::Gc<crate::UnityEngine::Camera>, visibleOnly: bool) -> i32;
            static fn FindNearestCharacterOnLine(text: __il::Gc<crate::TMPro::TMP_Text>, position: crate::UnityEngine::Vector3, line: i32, camera: __il::Gc<crate::UnityEngine::Camera>, visibleOnly: bool) -> i32;
            static fn FindNearestLine(text: __il::Gc<crate::TMPro::TMP_Text>, position: crate::UnityEngine::Vector3, camera: __il::Gc<crate::UnityEngine::Camera>) -> i32;
            static fn FindNearestLink(text: __il::Gc<crate::TMPro::TMP_Text>, position: crate::UnityEngine::Vector3, camera: __il::Gc<crate::UnityEngine::Camera>) -> i32;
            static fn FindNearestWord(text: __il::Gc<crate::TMPro::TMP_Text>, position: crate::UnityEngine::Vector3, camera: __il::Gc<crate::UnityEngine::Camera>) -> i32;
            static fn GetCursorIndexFromPosition_ByRefMut1(textComponent: __il::Gc<crate::TMPro::TMP_Text>, position: crate::UnityEngine::Vector3, camera: __il::Gc<crate::UnityEngine::Camera>, cursor: __il::ByRefMut<crate::TMPro::CaretPosition>) -> i32 = "GetCursorIndexFromPosition";
            static fn GetCursorIndexFromPosition_TMP_Text_Vector3_Camera0(textComponent: __il::Gc<crate::TMPro::TMP_Text>, position: crate::UnityEngine::Vector3, camera: __il::Gc<crate::UnityEngine::Camera>) -> i32 = "GetCursorIndexFromPosition";
            static fn GetHashCode(s: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetHashCodeCaseInSensitive(s: __il::Gc<__il::Il2CppString>) -> u32;
            static fn GetSimpleHashCode(s: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetSimpleHashCodeLowercase(s: __il::Gc<__il::Il2CppString>) -> u32;
            static fn HexToInt(hex: __il::Il2CppChar) -> i32;
            static fn IntersectLinePlane(line: crate::TMPro::TMP_TextUtilities_LineSegment, point: crate::UnityEngine::Vector3, normal: crate::UnityEngine::Vector3, intersectingPoint: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            static fn IsIntersectingRectTransform(rectTransform: __il::Gc<crate::UnityEngine::RectTransform>, position: crate::UnityEngine::Vector3, camera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            static fn PointIntersectRectangle(m: crate::UnityEngine::Vector3, a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3, c: crate::UnityEngine::Vector3, d: crate::UnityEngine::Vector3) -> bool;
            static fn ScreenPointToWorldPointInRectangle(transform: __il::Gc<crate::UnityEngine::Transform>, screenPoint: crate::UnityEngine::Vector2, cam: __il::Gc<crate::UnityEngine::Camera>, worldPoint: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            static fn StringHexToInt(s: __il::Gc<__il::Il2CppString>) -> i32;
            static fn ToLowerFast(c: __il::Il2CppChar) -> __il::Il2CppChar;
            static fn ToUpperASCIIFast(c: u32) -> u32;
            static fn ToUpperFast(c: __il::Il2CppChar) -> __il::Il2CppChar;
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_TextUtilities+LineSegment")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_TextUtilities/LineSegment", feature = "TMPro+TMP_TextUtilities+LineSegment")]
    struct TMP_TextUtilities_LineSegment {
        fields {
            pub Point1: crate::UnityEngine::Vector3,
            pub Point2: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn _ctor(p1: crate::UnityEngine::Vector3, p2: crate::UnityEngine::Vector3) = ".ctor";
        }
    }
}
