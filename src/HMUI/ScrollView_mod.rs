use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ScrollView")]
cordl_type! {
    #[il2cpp("HMUI", "ScrollView", feature = "HMUI+ScrollView")]
    class ScrollView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _viewport: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _contentRectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _scrollViewDirection: crate::HMUI::ScrollView_ScrollViewDirection,
            pub _pageUpButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _pageDownButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _verticalScrollIndicator: __il::Gc<crate::HMUI::VerticalScrollIndicator>,
            pub _verticalScrollController: __il::Gc<crate::HMUI::VerticalScrollController>,
            pub _smooth: f32,
            pub _joystickScrollSpeed: f32,
            pub _joystickQuickSnapMaxTime: f32,
            pub _scrollType: crate::HMUI::ScrollView_ScrollType,
            pub _fixedCellSize: f32,
            pub _scrollItemRelativeThresholdPosition: f32,
            pub _pageStepNormalizedSize: f32,
            pub _needsScrolling: bool,
            pub _scrollingLastFrame: bool,
            pub _isHoveredByPointer: bool,
            pub _shouldAnimate: bool,
            pub _platformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _scrollInputBlocker: __il::Gc<crate::HMUI::IScrollInputBlocker>,
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
            pub scrollPositionChangedEvent: __il::Gc<crate::System::Action_1<f32>>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _destinationPos: f32,
            pub _scrollFocusPositions: __il::Gc<__il::Il2CppArray<f32>>,
            pub _eventSystemListener: __il::Gc<crate::HMUI::EventSystemListener>,
            pub _lastJoystickScrollDirection: crate::HMUI::ScrollView_ScrollDirection,
            pub _joystickScrollStartTime: f32,
        }
        consts {
            kThumbstickThreshold: f32 = 0.01f32;
        }
        types {
            #[cfg(feature = "HMUI+ScrollView+ScrollDirection")]
            pub ScrollDirection = crate::HMUI::ScrollView_ScrollDirection;
            #[cfg(feature = "HMUI+ScrollView+ScrollType")]
            pub ScrollType = crate::HMUI::ScrollView_ScrollType;
            #[cfg(feature = "HMUI+ScrollView+ScrollViewDirection")]
            pub ScrollViewDirection = crate::HMUI::ScrollView_ScrollViewDirection;
        }
        methods {
            inst fn Awake();
            inst fn CheckScrollInput();
            inst fn CommitSingleAxisPosition(anchoredValue: f32);
            inst fn HandleJoystickWasCenteredThisFrame();
            inst fn HandleJoystickWasNotCenteredThisFrame(deltaPos: crate::UnityEngine::Vector2, scaledDeltaTime: f32);
            inst fn HandlePointerDidEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn HandlePointerDidExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn PageDownButtonPressed();
            inst fn PageUpButtonPressed();
            inst fn RefreshButtons();
            inst fn RefreshScrollIndicator();
            inst fn ResolveScrollDirection(deltaPos: crate::UnityEngine::Vector2) -> crate::HMUI::ScrollView_ScrollDirection;
            inst fn ScrollTo(destinationPos: f32, animated: bool);
            inst fn ScrollToByPercentage(value: f32);
            inst fn ScrollToEnd(animated: bool);
            inst fn ScrollToWorldPosition(worldPosition: crate::UnityEngine::Vector3, pageRelativePosition: f32, animated: bool);
            inst fn ScrollToWorldPositionIfOutsideArea(worldPosition: crate::UnityEngine::Vector3, pageRelativePosition: f32, relativeBoundaryStart: f32, relativeBoundaryEnd: f32, animated: bool);
            inst fn SetContentSize(contentSize: f32);
            inst fn SetDestinationPos(value: f32);
            inst fn Update();
            inst fn UpdateContentSize();
            inst fn UpdateVerticalScrollIndicator(posY: f32);
            inst fn WorldPositionToScrollViewPosition(worldPosition: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector2;
            inst fn _Awake_b__50_0(item: __il::Gc<crate::HMUI::ItemForFocussedScrolling>) -> f32 = "<Awake>b__50_0";
            inst fn _Awake_b__50_2(item: __il::Gc<crate::HMUI::ItemForFocussedScrolling>) -> f32 = "<Awake>b__50_2";
            inst fn _ctor() = ".ctor";
            inst fn add_scrollPositionChangedEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn get_contentSize() -> f32;
            inst fn get_contentTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_needsScrolling() -> bool;
            inst fn get_needsVerticalScrollController() -> bool;
            inst fn get_position() -> f32;
            inst fn get_scrollPageSize() -> f32;
            inst fn get_scrollableSize() -> f32;
            inst fn get_viewportTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn remove_scrollPositionChangedEvent(value: __il::Gc<crate::System::Action_1<f32>>);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+ScrollView+ScrollDirection")]
cordl_type! {
    #[il2cpp("HMUI", "ScrollView/ScrollDirection")]
    enum ScrollView_ScrollDirection: i32 {
        Down = 2i32,
        Left = 3i32,
        None = 0i32,
        Right = 4i32,
        Up = 1i32,
    }
}
#[cfg(feature = "cordl_class_HMUI+ScrollView+ScrollType")]
cordl_type! {
    #[il2cpp("HMUI", "ScrollView/ScrollType")]
    enum ScrollView_ScrollType: i32 {
        FixedCellSize = 1i32,
        FocusItems = 2i32,
        PageSize = 0i32,
    }
}
#[cfg(feature = "cordl_class_HMUI+ScrollView+ScrollViewDirection")]
cordl_type! {
    #[il2cpp("HMUI", "ScrollView/ScrollViewDirection")]
    enum ScrollView_ScrollViewDirection: i32 {
        Horizontal = 1i32,
        Vertical = 0i32,
    }
}
