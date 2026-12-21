use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+FastMouse")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "FastMouse", feature = "UnityEngine+InputSystem+FastMouse")]
    class FastMouse: crate::UnityEngine::InputSystem::Mouse {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IEventMerger,
            crate::UnityEngine::InputSystem::LowLevel::IInputStateCallbackReceiver,
        }
        consts {
            metadata: &'static str = "AutoWindowSpace;Vector2;Delta;Button;Axis;Digital;Integer;Mouse;Pointer";
        }
        methods {
            inst fn Initialize_ctrlMousebackButton(kButtonLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn Initialize_ctrlMouseclickCount(kIntegerLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn Initialize_ctrlMousedelta(kDeltaLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::DeltaControl>;
            inst fn Initialize_ctrlMousedeltadown(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousedeltaleft(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousedeltaright(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousedeltaup(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousedeltax(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousedeltay(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousedisplayIndex(kIntegerLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn Initialize_ctrlMouseforwardButton(kButtonLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn Initialize_ctrlMouseleftButton(kButtonLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn Initialize_ctrlMousemiddleButton(kButtonLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn Initialize_ctrlMousepointerId(kDigitalLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn Initialize_ctrlMouseposition(kVector2Layout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            inst fn Initialize_ctrlMousepositionx(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousepositiony(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousepress(kButtonLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn Initialize_ctrlMousepressure(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMouseradius(kVector2Layout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            inst fn Initialize_ctrlMouseradiusx(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMouseradiusy(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMouserightButton(kButtonLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn Initialize_ctrlMousescroll(kDeltaLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::DeltaControl>;
            inst fn Initialize_ctrlMousescrolldown(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousescrollleft(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousescrollright(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousescrollup(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousescrollx(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn Initialize_ctrlMousescrolly(kAxisLayout: crate::UnityEngine::InputSystem::Utilities::InternedString, parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            static fn MergeForward(currentEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, nextEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool;
            ctor fn New();
            inst fn OnNextUpdate();
            inst fn OnStateEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
            inst fn UnityEngine_InputSystem_LowLevel_IEventMerger_MergeForward(currentEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, nextEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool = "UnityEngine.InputSystem.LowLevel.IEventMerger.MergeForward";
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateCallbackReceiver_OnNextUpdate() = "UnityEngine.InputSystem.LowLevel.IInputStateCallbackReceiver.OnNextUpdate";
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateCallbackReceiver_OnStateEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) = "UnityEngine.InputSystem.LowLevel.IInputStateCallbackReceiver.OnStateEvent";
            inst fn _ctor() = ".ctor";
        }
    }
}
