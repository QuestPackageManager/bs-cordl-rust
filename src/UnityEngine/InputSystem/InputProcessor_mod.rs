use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputProcessor", feature = "UnityEngine+InputSystem+InputProcessor")]
    class InputProcessor: __il::Il2CppObject, contract = InputProcessor_Methods {
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputProcessor+CachingPolicy")]
            pub CachingPolicy = crate::UnityEngine::InputSystem::InputProcessor_CachingPolicy;
        }
        methods {
            static fn GetValueTypeFromType(processorType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            ctor fn New();
            abstract(5) fn Process(buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>);
            abstract(4) fn ProcessAsObject(value: __il::Gc<__il::Il2CppObject>, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_cachingPolicy() -> crate::UnityEngine::InputSystem::InputProcessor_CachingPolicy;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputProcessor+CachingPolicy")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputProcessor/CachingPolicy")]
    enum InputProcessor_CachingPolicy: i32 {
        CacheResult = 0i32,
        EvaluateOnEveryRead = 1i32,
    }
}
