use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+CoroutineTween+TweenRunner_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UI.CoroutineTween", "TweenRunner`1", feature = "UnityEngine+UI+CoroutineTween+TweenRunner_1")]
    class TweenRunner_1<T>: __il::Il2CppObject {
        fields {
            pub m_CoroutineContainer: __il::Gc<crate::UnityEngine::MonoBehaviour>,
            pub m_Tween: __il::Gc<crate::System::Collections::IEnumerator>,
        }
        methods {
            inst fn Init(coroutineContainer: __il::Gc<crate::UnityEngine::MonoBehaviour>);
            ctor fn New();
            static fn Start(tweenInfo: T) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn StartTween(info: T);
            inst fn StopTween();
            inst fn _ctor() = ".ctor";
        }
    }
}
