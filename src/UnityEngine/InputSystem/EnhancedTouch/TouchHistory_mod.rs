use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+EnhancedTouch+TouchHistory")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.EnhancedTouch", "TouchHistory", feature = "UnityEngine+InputSystem+EnhancedTouch+TouchHistory")]
    struct TouchHistory {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::EnhancedTouch::Touch>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<crate::UnityEngine::InputSystem::EnhancedTouch::Touch>,
            crate::System::Collections::Generic::IReadOnlyList_1<crate::UnityEngine::InputSystem::EnhancedTouch::Touch>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_History: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1<crate::UnityEngine::InputSystem::LowLevel::TouchState>>,
            pub m_Finger: __il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>,
            pub m_Count: i32,
            pub m_StartIndex: i32,
            pub m_Version: u32,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+EnhancedTouch+TouchHistory+Enumerator")]
            pub Enumerator = crate::UnityEngine::InputSystem::EnhancedTouch::TouchHistory_Enumerator;
        }
        methods {
            inst fn CheckValid();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::EnhancedTouch::Touch>>;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(finger: __il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>, history: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1<crate::UnityEngine::InputSystem::LowLevel::TouchState>>, startIndex: i32, count: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> crate::UnityEngine::InputSystem::EnhancedTouch::Touch;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+EnhancedTouch+TouchHistory+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.EnhancedTouch", "TouchHistory/Enumerator", feature = "UnityEngine+InputSystem+EnhancedTouch+TouchHistory+Enumerator")]
    class TouchHistory_Enumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::EnhancedTouch::Touch>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Owner: crate::UnityEngine::InputSystem::EnhancedTouch::TouchHistory,
            pub m_Index: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New(owner: crate::UnityEngine::InputSystem::EnhancedTouch::TouchHistory);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(owner: crate::UnityEngine::InputSystem::EnhancedTouch::TouchHistory) = ".ctor";
            inst fn get_Current() -> crate::UnityEngine::InputSystem::EnhancedTouch::Touch;
        }
    }
}
