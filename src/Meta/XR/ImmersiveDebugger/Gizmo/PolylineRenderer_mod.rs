use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Gizmo+PolylineRenderer")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Gizmo", "PolylineRenderer", feature = "Meta+XR+ImmersiveDebugger+Gizmo+PolylineRenderer")]
    class PolylineRenderer: __il::Il2CppObject {
        fields {
            pub _positions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _positionsNeedUpdate: bool,
            pub _colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
            pub _colorsNeedUpdate: bool,
            pub _bounds: crate::UnityEngine::Bounds,
            pub _baseMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _material: __il::Gc<crate::UnityEngine::Material>,
            pub _renderSinglePass: bool,
            pub _positionBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub _colorBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub _argsBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub _argsData: __il::Gc<__il::Il2CppArray<u32>>,
            pub _positionBufferShaderID: i32,
            pub _colorBufferShaderID: i32,
            pub _localToWorldShaderID: i32,
            pub _scaleShaderID: i32,
            pub _maxLineCount: i32,
            pub _matrix: crate::UnityEngine::Matrix4x4,
            pub _lineScaleFactor: f32,
        }
        methods {
            inst fn Cleanup();
            ctor fn New(material: __il::Gc<crate::UnityEngine::Material>, renderSinglePass: bool);
            inst fn PrepareColorBuffer(count: i32);
            inst fn RenderLines();
            inst fn SetColor(count: i32, color: crate::UnityEngine::Color);
            inst fn SetColors(count: i32, colors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color>>);
            inst fn SetDrawCount(c: i32);
            inst fn SetLines_Color0(positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, color: crate::UnityEngine::Color) = "SetLines";
            inst fn SetLines_List_1_i32_1(positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, colors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color>>, maxCount: i32) = "SetLines";
            inst fn SetPositions(count: i32, positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>);
            inst fn SetTransform(transform: __il::Gc<crate::UnityEngine::Transform>);
            inst fn _ctor(material: __il::Gc<crate::UnityEngine::Material>, renderSinglePass: bool) = ".ctor";
            inst fn get_BufferSize() -> i32;
            inst fn get_Copies() -> i32;
            inst fn get_LineScaleFactor() -> f32;
            inst fn set_LineScaleFactor(value: f32);
        }
    }
}
