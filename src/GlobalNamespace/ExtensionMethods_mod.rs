use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ExtensionMethods")]
cordl_type! {
    #[il2cpp("", "ExtensionMethods", feature = "ExtensionMethods")]
    class ExtensionMethods: __il::Il2CppObject {
        methods {
            static fn ContainsLayer(layerMask: crate::UnityEngine::LayerMask, layer: i32) -> bool;
            static fn CreateTexture2D(renderTexture: __il::Gc<crate::UnityEngine::RenderTexture>, textureFormat: crate::UnityEngine::TextureFormat) -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn GetFixedSeed_Component2(component: __il::Gc<crate::UnityEngine::Component>) -> i32 = "GetFixedSeed";
            static fn GetFixedSeed_GameObject1(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> i32 = "GetFixedSeed";
            static fn GetFixedSeed_Transform0(transform: __il::Gc<crate::UnityEngine::Transform>) -> i32 = "GetFixedSeed";
            static fn GetPath(current: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<__il::Il2CppString>;
            static fn GetRange<T>(list: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>, index: i32, count: i32) -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            static fn IsDescendantOf(transform: __il::Gc<crate::UnityEngine::Transform>, parent: __il::Gc<crate::UnityEngine::Transform>) -> bool;
            static fn LastUnsafe<T>(list: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>) -> T;
            static fn Reflect(source: crate::UnityEngine::Quaternion, normal: crate::UnityEngine::Vector3) -> crate::UnityEngine::Quaternion;
            static fn Rotate(vector: crate::UnityEngine::Vector2, rads: f32) -> crate::UnityEngine::Vector2;
            static fn SetLocalPositionAndRotation(tr: __il::Gc<crate::UnityEngine::Transform>, pos: crate::UnityEngine::Vector3, rot: crate::UnityEngine::Quaternion);
            static fn SetSeed(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>, seed: u32);
            static fn StartUniqueCoroutine_Func_1_0(m: __il::Gc<crate::UnityEngine::MonoBehaviour>, func: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Collections::IEnumerator>>>) -> __il::Gc<crate::UnityEngine::Coroutine> = "StartUniqueCoroutine";
            static fn StartUniqueCoroutine_Func_2_T1<T>(m: __il::Gc<crate::UnityEngine::MonoBehaviour>, func: __il::Gc<crate::System::Func_2<T, __il::Gc<crate::System::Collections::IEnumerator>>>, value: T) -> __il::Gc<crate::UnityEngine::Coroutine> = "StartUniqueCoroutine";
            static fn StopUniqueCoroutine_Func_1_0(m: __il::Gc<crate::UnityEngine::MonoBehaviour>, func: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Collections::IEnumerator>>>) = "StopUniqueCoroutine";
            static fn StopUniqueCoroutine_Func_2_1<T>(m: __il::Gc<crate::UnityEngine::MonoBehaviour>, func: __il::Gc<crate::System::Func_2<T, __il::Gc<crate::System::Collections::IEnumerator>>>) = "StopUniqueCoroutine";
        }
    }
}
