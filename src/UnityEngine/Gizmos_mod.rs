use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Gizmos")]
cordl_type! {
    #[il2cpp("UnityEngine", "Gizmos", feature = "UnityEngine+Gizmos")]
    class Gizmos: __il::Il2CppObject {
        methods {
            static fn DrawCube(center: crate::UnityEngine::Vector3, _cordl_size: crate::UnityEngine::Vector3);
            static fn DrawCube_Injected(center: __il::ByRef<crate::UnityEngine::Vector3>, _cordl_size: __il::ByRef<crate::UnityEngine::Vector3>);
            static fn DrawIcon(center: crate::UnityEngine::Vector3, name: __il::Gc<__il::Il2CppString>, allowScaling: bool, tint: crate::UnityEngine::Color);
            static fn DrawIcon_Injected(center: __il::ByRef<crate::UnityEngine::Vector3>, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, allowScaling: bool, tint: __il::ByRef<crate::UnityEngine::Color>);
            static fn DrawLine(from: crate::UnityEngine::Vector3, to: crate::UnityEngine::Vector3);
            static fn DrawLine_Injected(from: __il::ByRef<crate::UnityEngine::Vector3>, to: __il::ByRef<crate::UnityEngine::Vector3>);
            static fn DrawRay(from: crate::UnityEngine::Vector3, direction: crate::UnityEngine::Vector3);
            static fn DrawSphere(center: crate::UnityEngine::Vector3, radius: f32);
            static fn DrawSphere_Injected(center: __il::ByRef<crate::UnityEngine::Vector3>, radius: f32);
            static fn DrawWireCube(center: crate::UnityEngine::Vector3, _cordl_size: crate::UnityEngine::Vector3);
            static fn DrawWireCube_Injected(center: __il::ByRef<crate::UnityEngine::Vector3>, _cordl_size: __il::ByRef<crate::UnityEngine::Vector3>);
            static fn DrawWireSphere(center: crate::UnityEngine::Vector3, radius: f32);
            static fn DrawWireSphere_Injected(center: __il::ByRef<crate::UnityEngine::Vector3>, radius: f32);
            static fn set_color(value: crate::UnityEngine::Color);
            static fn set_color_Injected(value: __il::ByRef<crate::UnityEngine::Color>);
            static fn set_matrix(value: crate::UnityEngine::Matrix4x4);
            static fn set_matrix_Injected(value: __il::ByRef<crate::UnityEngine::Matrix4x4>);
        }
    }
}
