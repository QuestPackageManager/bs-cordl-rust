use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rect")]
cordl_type! {
    #[il2cpp("UnityEngine", "Rect", feature = "UnityEngine+Rect")]
    struct Rect {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rect>,
            crate::System::IFormattable,
        }
        fields {
            pub m_XMin: f32,
            pub m_YMin: f32,
            pub m_Width: f32,
            pub m_Height: f32,
        }
        methods {
            inst fn Contains_Vector2_0(point: crate::UnityEngine::Vector2) -> bool = "Contains";
            inst fn Contains_Vector3_1(point: crate::UnityEngine::Vector3) -> bool = "Contains";
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::Rect>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Rect1(other: crate::UnityEngine::Rect) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn MinMaxRect(xmin: f32, ymin: f32, xmax: f32, ymax: f32) -> crate::UnityEngine::Rect;
            static fn OrderMinMax(rect: __il::ByRef<crate::UnityEngine::Rect>) -> crate::UnityEngine::Rect;
            inst fn Overlaps_ByRef1(other: __il::ByRef<crate::UnityEngine::Rect>) -> bool = "Overlaps";
            inst fn Overlaps_Rect0(other: crate::UnityEngine::Rect) -> bool = "Overlaps";
            inst fn Overlaps_Rect__cordl_bool2(other: crate::UnityEngine::Rect, allowInverse: bool) -> bool = "Overlaps";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_Rect2(source: crate::UnityEngine::Rect) = ".ctor";
            inst fn _ctor_Vector2_Vector2_1(position: crate::UnityEngine::Vector2, _cordl_size: crate::UnityEngine::Vector2) = ".ctor";
            inst fn _ctor_f32_f32_f32_f32_0(x: f32, y: f32, width: f32, height: f32) = ".ctor";
            inst fn get_center() -> crate::UnityEngine::Vector2;
            inst fn get_height() -> f32;
            inst fn get_max() -> crate::UnityEngine::Vector2;
            inst fn get_min() -> crate::UnityEngine::Vector2;
            inst fn get_position() -> crate::UnityEngine::Vector2;
            inst fn get_size() -> crate::UnityEngine::Vector2;
            inst fn get_width() -> f32;
            inst fn get_x() -> f32;
            inst fn get_xMax() -> f32;
            inst fn get_xMin() -> f32;
            inst fn get_y() -> f32;
            inst fn get_yMax() -> f32;
            inst fn get_yMin() -> f32;
            static fn get_zero() -> crate::UnityEngine::Rect;
            static fn op_Equality(lhs: crate::UnityEngine::Rect, rhs: crate::UnityEngine::Rect) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::Rect, rhs: crate::UnityEngine::Rect) -> bool;
            inst fn set_height(value: f32);
            inst fn set_max(value: crate::UnityEngine::Vector2);
            inst fn set_min(value: crate::UnityEngine::Vector2);
            inst fn set_position(value: crate::UnityEngine::Vector2);
            inst fn set_size(value: crate::UnityEngine::Vector2);
            inst fn set_width(value: f32);
            inst fn set_x(value: f32);
            inst fn set_xMax(value: f32);
            inst fn set_xMin(value: f32);
            inst fn set_y(value: f32);
            inst fn set_yMax(value: f32);
            inst fn set_yMin(value: f32);
        }
    }
}
