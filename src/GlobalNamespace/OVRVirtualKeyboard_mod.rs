use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRVirtualKeyboard")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard", feature = "OVRVirtualKeyboard")]
    class OVRVirtualKeyboard: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub CommitText: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub Backspace: __il::Gc<crate::System::Action>,
            pub Enter: __il::Gc<crate::System::Action>,
            pub KeyboardShown: __il::Gc<crate::System::Action>,
            pub KeyboardHidden: __il::Gc<crate::System::Action>,
            pub _Collider_k__BackingField: __il::Gc<crate::UnityEngine::Collider>,
            pub InitialPosition: crate::GlobalNamespace::OVRVirtualKeyboard_KeyboardPosition,
            pub textCommitField: __il::Gc<crate::UnityEngine::UI::InputField>,
            pub textHandler: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard_AbstractTextHandler>,
            pub _runtimeTextHandler: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard_ITextHandler>,
            pub leftControllerRootTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub leftControllerDirectTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub rightControllerRootTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub rightControllerDirectTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub controllerDirectInteraction: bool,
            pub controllerRayInteraction: bool,
            pub controllerRaycaster: __il::Gc<crate::UnityEngine::EventSystems::OVRPhysicsRaycaster>,
            pub handLeft: __il::Gc<crate::GlobalNamespace::OVRHand>,
            pub handRight: __il::Gc<crate::GlobalNamespace::OVRHand>,
            pub handDirectInteraction: bool,
            pub handRayInteraction: bool,
            pub handRaycaster: __il::Gc<crate::UnityEngine::EventSystems::OVRPhysicsRaycaster>,
            pub keyboardModelShader: __il::Gc<crate::UnityEngine::Shader>,
            pub keyboardModelAlphaBlendShader: __il::Gc<crate::UnityEngine::Shader>,
            pub InputEnabled: bool,
            pub CommitTextEvent: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard_CommitTextUnityEvent>,
            pub BackspaceEvent: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
            pub EnterEvent: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
            pub KeyboardShownEvent: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
            pub KeyboardHiddenEvent: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
            pub isKeyboardCreated_: bool,
            pub keyboardSpace_: u64,
            pub virtualKeyboardTextures_: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u64, crate::GlobalNamespace::OVRVirtualKeyboard_VirtualKeyboardTextureInfo>>,
            pub virtualKeyboardScene_: crate::GlobalNamespace::OVRGLTFScene,
            pub virtualKeyboardModelKey_: u64,
            pub modelInitialized_: bool,
            pub modelAvailable_: bool,
            pub keyboardVisible_: bool,
            pub _interactorRootTransformOverride: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard_InteractorRootTransformOverride>,
            pub _inputSources: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard_IInputSource>>>,
            pub keyboardEventListener_: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard_KeyboardEventListener>,
            pub gltfModelCoroutine_: __il::Gc<crate::UnityEngine::Coroutine>,
            pub _gltfLoader: __il::Gc<crate::GlobalNamespace::OVRGLTFLoader>,
            pub _animationStateCount: i32,
            pub _animationStateBufferLength: i32,
            pub _animationStateBuffer: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "OVRVirtualKeyboard+AbstractTextHandler")]
            pub AbstractTextHandler = crate::GlobalNamespace::OVRVirtualKeyboard_AbstractTextHandler;
            #[cfg(feature = "OVRVirtualKeyboard+BaseInputSource")]
            pub BaseInputSource = crate::GlobalNamespace::OVRVirtualKeyboard_BaseInputSource;
            #[cfg(feature = "OVRVirtualKeyboard+CommitTextUnityEvent")]
            pub CommitTextUnityEvent = crate::GlobalNamespace::OVRVirtualKeyboard_CommitTextUnityEvent;
            #[cfg(feature = "OVRVirtualKeyboard+ControllerInputSource")]
            pub ControllerInputSource = crate::GlobalNamespace::OVRVirtualKeyboard_ControllerInputSource;
            #[cfg(feature = "OVRVirtualKeyboard+HandInputSource")]
            pub HandInputSource = crate::GlobalNamespace::OVRVirtualKeyboard_HandInputSource;
            #[cfg(feature = "OVRVirtualKeyboard+IInputSource")]
            IInputSource = crate::GlobalNamespace::OVRVirtualKeyboard_IInputSource;
            #[cfg(feature = "OVRVirtualKeyboard+ITextHandler")]
            ITextHandler = crate::GlobalNamespace::OVRVirtualKeyboard_ITextHandler;
            #[cfg(feature = "OVRVirtualKeyboard+InputSource")]
            pub InputSource = crate::GlobalNamespace::OVRVirtualKeyboard_InputSource;
            #[cfg(feature = "OVRVirtualKeyboard+InteractorRootTransformOverride")]
            pub InteractorRootTransformOverride = crate::GlobalNamespace::OVRVirtualKeyboard_InteractorRootTransformOverride;
            #[cfg(feature = "OVRVirtualKeyboard+KeyboardEventListener")]
            pub KeyboardEventListener = crate::GlobalNamespace::OVRVirtualKeyboard_KeyboardEventListener;
            #[cfg(feature = "OVRVirtualKeyboard+KeyboardPosition")]
            pub KeyboardPosition = crate::GlobalNamespace::OVRVirtualKeyboard_KeyboardPosition;
            #[cfg(feature = "OVRVirtualKeyboard+TextHandlerScope")]
            pub TextHandlerScope = crate::GlobalNamespace::OVRVirtualKeyboard_TextHandlerScope;
            #[cfg(feature = "OVRVirtualKeyboard+VirtualKeyboardTextureInfo")]
            pub VirtualKeyboardTextureInfo = crate::GlobalNamespace::OVRVirtualKeyboard_VirtualKeyboardTextureInfo;
            #[cfg(feature = "OVRVirtualKeyboard+WaitUntilKeyboardVisible")]
            pub WaitUntilKeyboardVisible = crate::GlobalNamespace::OVRVirtualKeyboard_WaitUntilKeyboardVisible;
        }
        methods {
            inst fn AnimationStateHandler(state: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationState>);
            inst fn AnimationStatesBufferProvider(bufferLength: i32, count: i32) -> crate::System::IntPtr;
            static fn ApplyHideFlags(t: __il::Gc<crate::UnityEngine::Transform>);
            inst fn AutoPopulate();
            inst fn Awake();
            inst fn ChangeTextContext(textContext: __il::Gc<__il::Il2CppString>);
            inst fn ChangeTextContextInternal(textContext: __il::Gc<__il::Il2CppString>);
            inst fn ComputeLocation(transform: __il::Gc<crate::UnityEngine::Transform>) -> crate::GlobalNamespace::OVRPlugin_VirtualKeyboardLocationInfo;
            inst fn DestroyKeyboard();
            inst fn GetKeyboardSpace() -> u64;
            inst fn HideKeyboard();
            inst fn InitializeGlTFModel() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn LateUpdate();
            inst fn LoadRuntimeVirtualKeyboardMesh();
            inst fn MaxElement(vec: crate::UnityEngine::Vector3) -> f32;
            ctor fn New();
            inst fn OnBackspace();
            inst fn OnCommitText(text: __il::Gc<__il::Il2CppString>);
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnEnter();
            inst fn OnKeyboardHidden();
            inst fn OnKeyboardShown();
            inst fn OnTextHandlerChange(textContext: __il::Gc<__il::Il2CppString>);
            inst fn PopulateCollision();
            inst fn Reset();
            inst fn SendVirtualKeyboardDirectInput(position: crate::UnityEngine::Vector3, source: crate::GlobalNamespace::OVRVirtualKeyboard_InputSource, isPressed: bool, interactorRootTransform: __il::Gc<crate::UnityEngine::Transform>);
            inst fn SendVirtualKeyboardInput(inputSource: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardInputSource, pose: crate::GlobalNamespace::OVRPose, isPressed: bool, interactorRootTransform: __il::Gc<crate::UnityEngine::Transform>);
            inst fn SendVirtualKeyboardRayInput(inputTransform: __il::Gc<crate::UnityEngine::Transform>, source: crate::GlobalNamespace::OVRVirtualKeyboard_InputSource, isPressed: bool, useRaycastMask: bool);
            inst fn SetKeyboardVisibility(visible: bool);
            inst fn ShowKeyboard();
            inst fn SyncKeyboardLocation();
            inst fn UnloadModel();
            inst fn Update();
            inst fn UpdateAnimationState();
            inst fn UpdateInputs();
            inst fn UpdateVisibleState();
            inst fn UseSuggestedLocation(position: crate::GlobalNamespace::OVRVirtualKeyboard_KeyboardPosition);
            inst fn _InitializeGlTFModel_b__92_0() -> __il::Gc<crate::System::IO::MemoryStream> = "<InitializeGlTFModel>b__92_0";
            inst fn _InitializeGlTFModel_b__92_1(rawUri: __il::Gc<__il::Il2CppString>, mat: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Texture2D> = "<InitializeGlTFModel>b__92_1";
            inst fn _ctor() = ".ctor";
            inst fn add_Backspace(value: __il::Gc<crate::System::Action>);
            inst fn add_CommitText(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_Enter(value: __il::Gc<crate::System::Action>);
            inst fn add_KeyboardHidden(value: __il::Gc<crate::System::Action>);
            inst fn add_KeyboardShown(value: __il::Gc<crate::System::Action>);
            inst fn get_Collider() -> __il::Gc<crate::UnityEngine::Collider>;
            inst fn get_TextCommitField() -> __il::Gc<crate::UnityEngine::UI::InputField>;
            inst fn get_TextHandler() -> __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard_ITextHandler>;
            inst fn remove_Backspace(value: __il::Gc<crate::System::Action>);
            inst fn remove_CommitText(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_Enter(value: __il::Gc<crate::System::Action>);
            inst fn remove_KeyboardHidden(value: __il::Gc<crate::System::Action>);
            inst fn remove_KeyboardShown(value: __il::Gc<crate::System::Action>);
            inst fn set_Collider(value: __il::Gc<crate::UnityEngine::Collider>);
            inst fn set_TextCommitField(value: __il::Gc<crate::UnityEngine::UI::InputField>);
            inst fn set_TextHandler(value: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard_ITextHandler>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+AbstractTextHandler")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/AbstractTextHandler", feature = "OVRVirtualKeyboard+AbstractTextHandler")]
    class OVRVirtualKeyboard_AbstractTextHandler: crate::UnityEngine::MonoBehaviour, contract = OVRVirtualKeyboard_AbstractTextHandler_Methods, marker = UnityObject {
        implements {
            crate::GlobalNamespace::OVRVirtualKeyboard_ITextHandler,
        }
        methods {
            abstract(19) fn AppendText(s: __il::Gc<__il::Il2CppString>);
            abstract(20) fn ApplyBackspace();
            abstract(21) fn MoveTextEnd();
            ctor fn New();
            abstract(18) fn Submit();
            inst fn _ctor() = ".ctor";
            abstract(17) fn get_IsFocused() -> bool;
            abstract(13) fn get_OnTextChanged() -> __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>;
            abstract(16) fn get_SubmitOnEnter() -> bool;
            abstract(15) fn get_Text() -> __il::Gc<__il::Il2CppString>;
            abstract(14) fn set_OnTextChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+BaseInputSource")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/BaseInputSource", feature = "OVRVirtualKeyboard+BaseInputSource")]
    class OVRVirtualKeyboard_BaseInputSource: __il::Il2CppObject, contract = OVRVirtualKeyboard_BaseInputSource_Methods {
        implements {
            crate::GlobalNamespace::OVRVirtualKeyboard_IInputSource,
            crate::System::IDisposable,
        }
        fields {
            pub _operatingWithoutOVRCameraRig: bool,
            pub _rig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
            pub _disposed: bool,
        }
        methods {
            inst fn Dispose();
            ctor fn New();
            inst fn OnUpdatedAnchors(obj: __il::Gc<crate::GlobalNamespace::OVRCameraRig>);
            inst fn Update();
            abstract(6) fn UpdateInput();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+CommitTextUnityEvent")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/CommitTextUnityEvent", feature = "OVRVirtualKeyboard+CommitTextUnityEvent")]
    class OVRVirtualKeyboard_CommitTextUnityEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+ControllerInputSource")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/ControllerInputSource", feature = "OVRVirtualKeyboard+ControllerInputSource")]
    class OVRVirtualKeyboard_ControllerInputSource: crate::GlobalNamespace::OVRVirtualKeyboard_BaseInputSource {
        fields {
            pub _rootTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _directTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _inputSource: crate::GlobalNamespace::OVRVirtualKeyboard_InputSource,
            pub _controllerType: crate::GlobalNamespace::OVRInput_Controller,
            pub _keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>,
            pub _lastFrameCount: i32,
        }
        methods {
            ctor fn New(keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>, inputSource: crate::GlobalNamespace::OVRVirtualKeyboard_InputSource, controllerType: crate::GlobalNamespace::OVRInput_Controller, rootTransform: __il::Gc<crate::UnityEngine::Transform>, directTransform: __il::Gc<crate::UnityEngine::Transform>);
            virtual(6) fn UpdateInput();
            inst fn _ctor(keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>, inputSource: crate::GlobalNamespace::OVRVirtualKeyboard_InputSource, controllerType: crate::GlobalNamespace::OVRInput_Controller, rootTransform: __il::Gc<crate::UnityEngine::Transform>, directTransform: __il::Gc<crate::UnityEngine::Transform>) = ".ctor";
            inst fn get_TriggerIsPressed() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+HandInputSource")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/HandInputSource", feature = "OVRVirtualKeyboard+HandInputSource")]
    class OVRVirtualKeyboard_HandInputSource: crate::GlobalNamespace::OVRVirtualKeyboard_BaseInputSource {
        fields {
            pub _hand: __il::Gc<crate::GlobalNamespace::OVRHand>,
            pub _inputSource: crate::GlobalNamespace::OVRVirtualKeyboard_InputSource,
            pub _keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>,
            pub _skeleton: __il::Gc<crate::GlobalNamespace::OVRSkeleton>,
            pub _lastFrameCount: i32,
        }
        methods {
            ctor fn New(keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>, inputSource: crate::GlobalNamespace::OVRVirtualKeyboard_InputSource, hand: __il::Gc<crate::GlobalNamespace::OVRHand>);
            virtual(6) fn UpdateInput();
            inst fn _ctor(keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>, inputSource: crate::GlobalNamespace::OVRVirtualKeyboard_InputSource, hand: __il::Gc<crate::GlobalNamespace::OVRHand>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+IInputSource")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/IInputSource", feature = "OVRVirtualKeyboard+IInputSource")]
    interface OVRVirtualKeyboard_IInputSource, contract = OVRVirtualKeyboard_IInputSource_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn Update();
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+ITextHandler")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/ITextHandler", feature = "OVRVirtualKeyboard+ITextHandler")]
    interface OVRVirtualKeyboard_ITextHandler, contract = OVRVirtualKeyboard_ITextHandler_Methods {
        methods {
            virtual(6) fn AppendText(s: __il::Gc<__il::Il2CppString>);
            virtual(7) fn ApplyBackspace();
            virtual(8) fn MoveTextEnd();
            virtual(5) fn Submit();
            virtual(4) fn get_IsFocused() -> bool;
            virtual(1) fn get_OnTextChanged() -> __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>;
            virtual(3) fn get_SubmitOnEnter() -> bool;
            virtual(2) fn get_Text() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn set_OnTextChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+InputSource")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/InputSource")]
    enum OVRVirtualKeyboard_InputSource: i32 {
        ControllerLeft = 0i32,
        ControllerRight = 1i32,
        HandLeft = 2i32,
        HandRight = 3i32,
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+InteractorRootTransformOverride")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/InteractorRootTransformOverride", feature = "OVRVirtualKeyboard+InteractorRootTransformOverride")]
    class OVRVirtualKeyboard_InteractorRootTransformOverride: __il::Il2CppObject {
        fields {
            pub applyQueue: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::GlobalNamespace::OVRVirtualKeyboard_InteractorRootTransformOverride_InteractorRootOverrideData>>,
            pub revertQueue: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::GlobalNamespace::OVRVirtualKeyboard_InteractorRootTransformOverride_InteractorRootOverrideData>>,
        }
        types {
            #[cfg(feature = "OVRVirtualKeyboard+InteractorRootTransformOverride+InteractorRootOverrideData")]
            pub InteractorRootOverrideData = crate::GlobalNamespace::OVRVirtualKeyboard_InteractorRootTransformOverride_InteractorRootOverrideData;
        }
        methods {
            static fn ApplyOverride(interactorOverride: crate::GlobalNamespace::OVRVirtualKeyboard_InteractorRootTransformOverride_InteractorRootOverrideData) -> bool;
            inst fn Enqueue(interactorRootTransform: __il::Gc<crate::UnityEngine::Transform>, interactorRootPose: crate::GlobalNamespace::OVRPlugin_Posef);
            inst fn LateApply(coroutineRunner: __il::Gc<crate::UnityEngine::MonoBehaviour>);
            ctor fn New();
            inst fn Reset();
            inst fn RevertInteractorOverrides() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_OVRVirtualKeyboard+InteractorRootTransformOverride+InteractorRootOverrideData"
)]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/InteractorRootTransformOverride/InteractorRootOverrideData", feature = "OVRVirtualKeyboard+InteractorRootTransformOverride+InteractorRootOverrideData")]
    struct OVRVirtualKeyboard_InteractorRootTransformOverride_InteractorRootOverrideData {
        fields {
            pub root: __il::Gc<crate::UnityEngine::Transform>,
            pub originalPose: crate::GlobalNamespace::OVRPose,
            pub targetPose: crate::GlobalNamespace::OVRPose,
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+KeyboardEventListener")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/KeyboardEventListener", feature = "OVRVirtualKeyboard+KeyboardEventListener")]
    class OVRVirtualKeyboard_KeyboardEventListener: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::OVRManager_EventListener,
        }
        fields {
            pub keyboard_: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>,
        }
        methods {
            ctor fn New(keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>);
            inst fn OnEvent(eventDataBuffer: crate::GlobalNamespace::OVRPlugin_EventDataBuffer);
            inst fn _ctor(keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+KeyboardPosition")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/KeyboardPosition")]
    enum OVRVirtualKeyboard_KeyboardPosition: i32 {
        Far = 0i32,
        Direct = 1i32,
        Custom = 2i32,
        ;
        Near = Direct,
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+TextHandlerScope")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/TextHandlerScope", feature = "OVRVirtualKeyboard+TextHandlerScope")]
    class OVRVirtualKeyboard_TextHandlerScope: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::OVRVirtualKeyboard_ITextHandler,
            crate::System::IDisposable,
        }
        fields {
            pub _textHandler: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard_ITextHandler>,
            pub _textChangeHandler: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn AppendText(s: __il::Gc<__il::Il2CppString>);
            inst fn ApplyBackspace();
            inst fn Dispose();
            inst fn MoveTextEnd();
            ctor fn New(textHandler: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard_ITextHandler>, textChangeHandler: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn Submit();
            inst fn _ctor(textHandler: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard_ITextHandler>, textChangeHandler: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_IsFocused() -> bool;
            inst fn get_OnTextChanged() -> __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_SubmitOnEnter() -> bool;
            inst fn get_Text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_OnTextChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+VirtualKeyboardTextureInfo")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/VirtualKeyboardTextureInfo", feature = "OVRVirtualKeyboard+VirtualKeyboardTextureInfo")]
    struct OVRVirtualKeyboard_VirtualKeyboardTextureInfo {
        fields {
            pub buffer: crate::System::IntPtr,
            pub bufferLength: u32,
            pub texture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub hasTexture: bool,
            pub materials: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboard+WaitUntilKeyboardVisible")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboard/WaitUntilKeyboardVisible", feature = "OVRVirtualKeyboard+WaitUntilKeyboardVisible")]
    class OVRVirtualKeyboard_WaitUntilKeyboardVisible: crate::UnityEngine::CustomYieldInstruction {
        fields {
            pub _keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>,
        }
        methods {
            ctor fn New(keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>);
            inst fn _ctor(keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>) = ".ctor";
            virtual(7) fn get_keepWaiting() -> bool;
        }
    }
}
