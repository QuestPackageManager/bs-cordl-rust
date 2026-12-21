use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VertexAttributeDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VertexAttributeDescriptor", feature = "UnityEngine+Rendering+VertexAttributeDescriptor")]
    struct VertexAttributeDescriptor {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::VertexAttributeDescriptor>,
        }
        fields {
            pub _attribute_k__BackingField: crate::UnityEngine::Rendering::VertexAttribute,
            pub _format_k__BackingField: crate::UnityEngine::Rendering::VertexAttributeFormat,
            pub _dimension_k__BackingField: i32,
            pub _stream_k__BackingField: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_VertexAttributeDescriptor1(other: crate::UnityEngine::Rendering::VertexAttributeDescriptor) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(attribute: crate::UnityEngine::Rendering::VertexAttribute, format: crate::UnityEngine::Rendering::VertexAttributeFormat, dimension: i32, stream: i32) = ".ctor";
            inst fn get_attribute() -> crate::UnityEngine::Rendering::VertexAttribute;
            inst fn get_dimension() -> i32;
            inst fn get_format() -> crate::UnityEngine::Rendering::VertexAttributeFormat;
            inst fn get_stream() -> i32;
            inst fn set_attribute(value: crate::UnityEngine::Rendering::VertexAttribute);
            inst fn set_dimension(value: i32);
            inst fn set_format(value: crate::UnityEngine::Rendering::VertexAttributeFormat);
            inst fn set_stream(value: i32);
        }
    }
}
