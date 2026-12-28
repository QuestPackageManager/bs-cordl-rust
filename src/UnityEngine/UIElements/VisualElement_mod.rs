use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElement")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElement", feature = "UnityEngine+UIElements+VisualElement")]
    class VisualElement: crate::UnityEngine::UIElements::Focusable, fields_at = 0x2c {
        implements {
            crate::UnityEngine::UIElements::Experimental::ITransitionAnimations,
            crate::UnityEngine::UIElements::IExperimentalFeatures,
            crate::UnityEngine::UIElements::IResolvedStyle,
            crate::UnityEngine::UIElements::IStylePropertyAnimations,
            crate::UnityEngine::UIElements::IVisualElementScheduler,
        }
        fields {
            pub _UnityEngine_UIElements_IStylePropertyAnimations_runningAnimationCount_k__BackingField: i32,
            pub _UnityEngine_UIElements_IStylePropertyAnimations_completedAnimationCount_k__BackingField: i32,
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_ClassList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_PropertyBag: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::PropertyName, __il::Gc<__il::Il2CppObject>>>,
            pub m_Flags: crate::UnityEngine::UIElements::VisualElementFlags,
            pub m_ViewDataKey: __il::Gc<__il::Il2CppString>,
            pub m_RenderHints: crate::UnityEngine::UIElements::RenderHints,
            pub lastLayout: crate::UnityEngine::Rect,
            pub lastPseudoPadding: crate::UnityEngine::Rect,
            pub renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub nestedRenderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub hierarchyDepth: i32,
            pub insertionIndex: i32,
            pub m_Layout: crate::UnityEngine::Rect,
            pub m_BoundingBox: crate::UnityEngine::Rect,
            pub m_WorldBoundingBox: crate::UnityEngine::Rect,
            pub m_WorldTransformCache: crate::UnityEngine::Matrix4x4,
            pub m_WorldTransformInverseCache: crate::UnityEngine::Matrix4x4,
            pub triggerPseudoMask: crate::UnityEngine::UIElements::PseudoStates,
            pub dependencyPseudoMask: crate::UnityEngine::UIElements::PseudoStates,
            pub m_PseudoStates: crate::UnityEngine::UIElements::PseudoStates,
            pub _containedPointerIds_k__BackingField: i32,
            pub m_PickingMode: crate::UnityEngine::UIElements::PickingMode,
            pub m_LayoutNode: crate::UnityEngine::UIElements::Layout::LayoutNode,
            pub m_Style: crate::UnityEngine::UIElements::ComputedStyle,
            pub variableContext: __il::Gc<crate::UnityEngine::UIElements::StyleVariableContext>,
            pub inheritedStylesHash: i32,
            pub controlid: u32,
            pub imguiContainerDescendantCount: i32,
            pub m_EnabledSelf: bool,
            pub m_LanguageDirection: crate::UnityEngine::UIElements::LanguageDirection,
            pub m_LocalLanguageDirection: crate::UnityEngine::UIElements::LanguageDirection,
            pub _generateVisualContent_k__BackingField: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>,
            pub m_RunningAnimations: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Experimental::IValueAnimationUpdate>>>,
            pub m_DataSource: __il::Gc<__il::Il2CppObject>,
            pub m_DataSourcePath: __il::Gc<crate::UnityEngine::UIElements::PathRef>,
            pub m_Bindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Binding>>>,
            pub _dataSourceType_k__BackingField: __il::Gc<crate::System::Type>,
            pub m_TrickleDownHandleEventCategories: i32,
            pub m_BubbleUpHandleEventCategories: i32,
            pub m_BubbleUpEventCallbackCategories: i32,
            pub m_TrickleDownEventCallbackCategories: i32,
            pub m_EventInterestSelfCategories: i32,
            pub m_CachedEventInterestParentCategories: i32,
            pub m_NextParentCachedVersion: u32,
            pub m_NextParentRequiredVersion: u32,
            pub m_CachedNextParentWithEventInterests: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _hierarchy_k__BackingField: crate::UnityEngine::UIElements::VisualElement_Hierarchy,
            pub _cacheAsBitmap_k__BackingField: bool,
            pub m_PhysicalParent: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_LogicalParent: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub _elementPanel_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>,
            pub m_VisualTreeAssetSource: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
            pub inlineStyleAccess: __il::Gc<crate::UnityEngine::UIElements::InlineStyleAccess>,
            pub resolvedStyleAccess: __il::Gc<crate::UnityEngine::UIElements::ResolvedStyleAccess>,
            pub styleSheetList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheet>>>,
            pub m_TypeData: __il::Gc<crate::UnityEngine::UIElements::VisualElement_TypeData>,
        }
        consts {
            k_LinkedTemplateAssetOwnerPropertyName: &'static str = "--unity-linked-template-asset-owner";
            k_RootVisualContainerName: &'static str = "rootVisualContainer";
            k_VisualElementAssetPropertyName: &'static str = "--unity-visual-element-asset-property";
            worldBoundingBoxDirtyDependencies: i32 = 25i32;
            worldTransformInverseDirtyDependencies: i32 = 3i32;
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+VisualElement+BaseVisualElementScheduledItem")]
            pub BaseVisualElementScheduledItem = crate::UnityEngine::UIElements::VisualElement_BaseVisualElementScheduledItem;
            #[cfg(feature = "UnityEngine+UIElements+VisualElement+CustomStyleAccess")]
            pub CustomStyleAccess = crate::UnityEngine::UIElements::VisualElement_CustomStyleAccess;
            #[cfg(feature = "UnityEngine+UIElements+VisualElement+Hierarchy")]
            pub Hierarchy = crate::UnityEngine::UIElements::VisualElement_Hierarchy;
            #[cfg(feature = "UnityEngine+UIElements+VisualElement+MeasureMode")]
            pub MeasureMode = crate::UnityEngine::UIElements::VisualElement_MeasureMode;
            #[cfg(feature = "UnityEngine+UIElements+VisualElement+SimpleScheduledItem")]
            pub SimpleScheduledItem = crate::UnityEngine::UIElements::VisualElement_SimpleScheduledItem;
            #[cfg(feature = "UnityEngine+UIElements+VisualElement+TimerStateScheduledItem")]
            pub TimerStateScheduledItem = crate::UnityEngine::UIElements::VisualElement_TimerStateScheduledItem;
            #[cfg(feature = "UnityEngine+UIElements+VisualElement+TypeData")]
            pub TypeData = crate::UnityEngine::UIElements::VisualElement_TypeData;
            #[cfg(feature = "UnityEngine+UIElements+VisualElement+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::VisualElement_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+VisualElement+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::VisualElement_UxmlTraits;
            #[cfg(feature = "UnityEngine+UIElements+VisualElement+VisualElementScheduledItem_1")]
            pub VisualElementScheduledItem_1<ActionType> = crate::UnityEngine::UIElements::VisualElement_VisualElementScheduledItem_1<ActionType>;
        }
        methods {
            inst fn AddEventCallbackCategories(eventCategories: i32, callbackOptions: crate::UnityEngine::UIElements::CallbackOptions);
            inst fn AddStyleSheetPath(sheetPath: __il::Gc<__il::Il2CppString>);
            inst fn AddToClassList(className: __il::Gc<__il::Il2CppString>);
            inst fn Add_VisualElement0(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = "Add";
            inst fn Add__cordl_bool1(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ignoreContentContainer: bool) = "Add";
            inst fn AssignMeasureFunction();
            static fn AssignStyleValues(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, src: crate::UnityEngine::UIElements::Experimental::StyleValues);
            inst fn AttachDataSource();
            inst fn BringToFront();
            static fn CalculateConservativeBounds(matrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, bounds: crate::UnityEngine::Bounds) -> crate::UnityEngine::Bounds;
            static fn CalculateConservativeRect(matrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, rect: crate::UnityEngine::Rect) -> crate::UnityEngine::Rect;
            inst fn ChangeIMGUIContainerCount(delta: i32);
            static fn CheckUserKeyArgument(key: crate::UnityEngine::PropertyName);
            inst fn ChildCount(ignoreContentContainer: bool) -> i32;
            inst fn Children() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn ClassListContains(cls: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Clear();
            inst fn ClearManualLayout();
            inst fn ClearProperty(key: crate::UnityEngine::PropertyName) -> bool;
            static fn ComputeAAAlignedBound(position: crate::UnityEngine::Rect, mat: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Rect;
            inst fn Contains(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            virtual(136) fn ContainsPoint(localPoint: crate::UnityEngine::Vector2) -> bool;
            inst fn CreateBindingRequests();
            inst fn DetachDataSource();
            inst fn DirtyNextParentWithEventInterests();
            virtual(137) fn DoMeasure(desiredWidth: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, desiredHeight: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode) -> crate::UnityEngine::Vector2;
            inst fn ElementAt(index: i32) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn ElementAtTreePath(childIndexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn EnableInClassList(className: __il::Gc<__il::Il2CppString>, enable: bool);
            inst fn EnsureWorldTransformAndClipUpToDate();
            virtual(1) fn Finalize();
            inst fn FinalizeLayout();
            inst fn FindCommonAncestor(other: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn FindElementInTree(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, outChildIndexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> bool;
            inst fn Focus();
            inst fn GatherAllChildren(elements: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn GetAnimationSystem() -> __il::Gc<crate::UnityEngine::UIElements::VisualElementAnimationSystem>;
            inst fn GetCachedNextParentWithEventInterests(nextParent: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>) -> bool;
            inst fn GetClassesForIteration() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetFirstAncestorOfType<T>() -> T;
            inst fn GetFirstAncestorWhere(predicate: __il::Gc<crate::System::Predicate_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn GetFirstOfType<T>() -> T;
            inst fn GetFullHierarchicalViewDataKey_1() -> __il::Gc<__il::Il2CppString> = "GetFullHierarchicalViewDataKey";
            inst fn GetFullHierarchicalViewDataKey_StringBuilder0(key: __il::Gc<crate::System::Text::StringBuilder>) = "GetFullHierarchicalViewDataKey";
            inst fn GetNextElementDepthFirst() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn GetOrCreateViewData<T>(existing: __il::Gc<__il::Il2CppObject>, key: __il::Gc<__il::Il2CppString>) -> T;
            inst fn GetParentSizeForLengthConversion(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, subPropertyIndex: i32) -> crate::System::Nullable_1<f32>;
            inst fn GetPivotedMatrixWithLayout(result: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn GetPreviousElementDepthFirst() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn GetProperty(key: crate::UnityEngine::PropertyName) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetRootVisualContainer(stopAtNearestRoot: bool) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn GetStylePropertyAnimationSystem() -> __il::Gc<crate::UnityEngine::UIElements::IStylePropertyAnimationSystem>;
            inst fn HasBubbleUpEventCallbacks(eventCategories: i32) -> bool;
            inst fn HasBubbleUpEventInterests(eventCategories: i32) -> bool;
            inst fn HasBubbleUpHandleEvent(eventCategories: i32) -> bool;
            inst fn HasChangedPanel(prevPanel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn HasParentEventInterests_EventCategory0(eventCategory: crate::UnityEngine::UIElements::EventCategory) -> bool = "HasParentEventInterests";
            inst fn HasParentEventInterests_i32_1(eventCategories: i32) -> bool = "HasParentEventInterests";
            inst fn HasProperty(key: crate::UnityEngine::PropertyName) -> bool;
            inst fn HasSelfEventInterests_EventCategory0(eventCategory: crate::UnityEngine::UIElements::EventCategory) -> bool = "HasSelfEventInterests";
            inst fn HasSelfEventInterests_i32_1(eventCategories: i32) -> bool = "HasSelfEventInterests";
            inst fn HasTrickleDownEventCallbacks(eventCategories: i32) -> bool;
            inst fn HasTrickleDownEventInterests(eventCategories: i32) -> bool;
            inst fn HasTrickleDownHandleEvent(eventCategories: i32) -> bool;
            inst fn IncrementVersion(changeType: crate::UnityEngine::UIElements::VersionChangeType);
            inst fn IndexOf_VisualElement0(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> i32 = "IndexOf";
            inst fn IndexOf__cordl_bool1(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ignoreContentContainer: bool) -> i32 = "IndexOf";
            inst fn Insert__cordl_bool1(index: i32, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ignoreContentContainer: bool) = "Insert";
            inst fn Insert_i32_VisualElement0(index: i32, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = "Insert";
            inst fn InvokeGenerateVisualContent(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn InvokeHierarchyChanged(changeType: crate::UnityEngine::UIElements::HierarchyChangeType, additionalContext: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            static fn IsPartOfCapturedChain(_cordl_self: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, capturingElement: __il::ByRef<__il::Gc<crate::UnityEngine::UIElements::IEventHandler>>) -> bool;
            inst fn MarkDirtyRepaint();
            inst fn MarkRenderHintsClean();
            static fn Max(a: f32, b: f32, c: f32, d: f32) -> f32;
            static fn Measure(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, node: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutNode>, width: f32, widthMode: crate::UnityEngine::UIElements::Layout::LayoutMeasureMode, height: f32, heightMode: crate::UnityEngine::UIElements::Layout::LayoutMeasureMode, result: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutSize>);
            static fn Min(a: f32, b: f32, c: f32, d: f32) -> f32;
            static fn MultiplyMatrix34(lhs: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, rhs: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, res: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn MultiplyMatrix44Point2(lhs: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, point: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn MultiplyMatrix44Point2ToPoint3(lhs: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, point: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector3;
            static fn MultiplyMatrix44Point3ToPoint2(lhs: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, point: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector2;
            static fn MultiplyVector2(lhs: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, vector: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            ctor fn New();
            virtual(139) fn OnChildAdded(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(140) fn OnChildRemoved(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(135) fn OnViewDataReady();
            static fn OrderMinMaxBounds(bounds: __il::ByRefMut<crate::UnityEngine::Bounds>);
            static fn OrderMinMaxRect(rect: __il::ByRefMut<crate::UnityEngine::Rect>);
            inst fn OverwriteFromViewData(obj: __il::Gc<__il::Il2CppObject>, key: __il::Gc<__il::Il2CppString>);
            inst fn PlaceBehind(sibling: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn ProcessBindingRequests();
            inst fn PropagateCachedNextParentWithEventInterests(nextParent: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, stopParent: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn PropagateEnabledToChildren(value: bool);
            inst fn ReadCurrentValues(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, targetValuesToRead: crate::UnityEngine::UIElements::Experimental::StyleValues) -> crate::UnityEngine::UIElements::Experimental::StyleValues;
            inst fn RegisterAnimation(anim: __il::Gc<crate::UnityEngine::UIElements::Experimental::IValueAnimationUpdate>);
            inst fn RegisterRunningAnimations();
            inst fn Remove(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn RemoveFromClassList(className: __il::Gc<__il::Il2CppString>);
            inst fn RemoveFromHierarchy();
            inst fn RemoveMeasureFunction();
            inst fn ResolveLengthValue(length: crate::UnityEngine::UIElements::Length, isRow: bool) -> crate::UnityEngine::UIElements::StyleFloat;
            inst fn ResolveRotation() -> crate::UnityEngine::Quaternion;
            inst fn ResolveScale() -> crate::UnityEngine::Vector3;
            inst fn ResolveTransformOrigin() -> crate::UnityEngine::Vector3;
            inst fn ResolveTranslate() -> crate::UnityEngine::Vector3;
            inst fn RetargetElement(retargetAgainst: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn SaveViewData();
            inst fn SendEvent_DispatchMode1(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>, dispatchMode: crate::UnityEngine::UIElements::DispatchMode) = "SendEvent";
            inst fn SendEvent_EventBase0(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>) = "SendEvent";
            inst fn SendToBack();
            inst fn SetActivePseudoState(value: bool);
            inst fn SetAsNextParentWithEventInterests();
            inst fn SetCheckedPseudoState(value: bool);
            inst fn SetComputedStyle(newStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>);
            inst fn SetEnabled(value: bool);
            inst fn SetEnabledFromHierarchyPrivate(state: bool) -> bool;
            inst fn SetInlineRule(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, rule: __il::Gc<crate::UnityEngine::UIElements::StyleRule>);
            inst fn SetPanel(p: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn SetProperty(key: crate::UnityEngine::PropertyName, value: __il::Gc<__il::Il2CppObject>);
            inst fn SetPropertyInternal(key: crate::UnityEngine::PropertyName, value: __il::Gc<__il::Il2CppObject>);
            inst fn SetTooltip(e: __il::Gc<crate::UnityEngine::UIElements::TooltipEvent>);
            inst fn ShouldClip() -> bool;
            inst fn Start(fromValueGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, crate::UnityEngine::UIElements::Experimental::StyleValues>>, to: crate::UnityEngine::UIElements::Experimental::StyleValues, durationMs: i32) -> __il::Gc<crate::UnityEngine::UIElements::Experimental::ValueAnimation_1<crate::UnityEngine::UIElements::Experimental::StyleValues>>;
            static fn StartAnimation<T>(anim: __il::Gc<crate::UnityEngine::UIElements::Experimental::ValueAnimation_1<T>>, fromValueGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, T>>, to: T, durationMs: i32, onValueChanged: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, T>>) -> __il::Gc<crate::UnityEngine::UIElements::Experimental::ValueAnimation_1<T>>;
            inst fn TimeSinceStartupMs() -> i64;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TrackSource(previous: __il::Gc<__il::Il2CppObject>, current: __il::Gc<__il::Il2CppObject>);
            static fn TransformAlignedBounds(matrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, bounds: __il::ByRefMut<crate::UnityEngine::Bounds>);
            inst fn TransformAlignedBoundsToParentSpace(bounds: __il::ByRefMut<crate::UnityEngine::Bounds>);
            static fn TransformAlignedRect(matrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, rect: __il::ByRefMut<crate::UnityEngine::Rect>);
            inst fn TransformAlignedRectToParentSpace(rect: __il::ByRefMut<crate::UnityEngine::Rect>);
            static fn TranslateMatrix34(lhs: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, rhs: crate::UnityEngine::Vector3, res: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn TranslateMatrix34InPlace(lhs: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, rhs: crate::UnityEngine::Vector3);
            inst fn TryConvertBackgroundSizeUnits(from: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundSize>, to: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundSize>) -> bool;
            inst fn TryConvertLengthUnits(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: __il::ByRefMut<crate::UnityEngine::UIElements::Length>, to: __il::ByRefMut<crate::UnityEngine::UIElements::Length>, subPropertyIndex: i32) -> bool;
            inst fn TryConvertTransformOriginUnits(from: __il::ByRefMut<crate::UnityEngine::UIElements::TransformOrigin>, to: __il::ByRefMut<crate::UnityEngine::UIElements::TransformOrigin>) -> bool;
            inst fn TryConvertTranslateUnits(from: __il::ByRefMut<crate::UnityEngine::UIElements::Translate>, to: __il::ByRefMut<crate::UnityEngine::UIElements::Translate>) -> bool;
            inst fn TryGetBinding(bindingId: crate::UnityEngine::UIElements::BindingId, binding: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::Binding>>) -> bool;
            inst fn UnityEngine_UIElements_Experimental_ITransitionAnimations_Start(to: crate::UnityEngine::UIElements::Experimental::StyleValues, durationMs: i32) -> __il::Gc<crate::UnityEngine::UIElements::Experimental::ValueAnimation_1<crate::UnityEngine::UIElements::Experimental::StyleValues>> = "UnityEngine.UIElements.Experimental.ITransitionAnimations.Start";
            inst fn UnityEngine_UIElements_IExperimentalFeatures_get_animation() -> __il::Gc<crate::UnityEngine::UIElements::Experimental::ITransitionAnimations> = "UnityEngine.UIElements.IExperimentalFeatures.get_animation";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_alignContent() -> crate::UnityEngine::UIElements::Align = "UnityEngine.UIElements.IResolvedStyle.get_alignContent";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_alignItems() -> crate::UnityEngine::UIElements::Align = "UnityEngine.UIElements.IResolvedStyle.get_alignItems";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_alignSelf() -> crate::UnityEngine::UIElements::Align = "UnityEngine.UIElements.IResolvedStyle.get_alignSelf";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_aspectRatio() -> crate::UnityEngine::UIElements::Ratio = "UnityEngine.UIElements.IResolvedStyle.get_aspectRatio";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_backgroundColor() -> crate::UnityEngine::Color = "UnityEngine.UIElements.IResolvedStyle.get_backgroundColor";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_backgroundImage() -> crate::UnityEngine::UIElements::Background = "UnityEngine.UIElements.IResolvedStyle.get_backgroundImage";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_backgroundPositionX() -> crate::UnityEngine::UIElements::BackgroundPosition = "UnityEngine.UIElements.IResolvedStyle.get_backgroundPositionX";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_backgroundPositionY() -> crate::UnityEngine::UIElements::BackgroundPosition = "UnityEngine.UIElements.IResolvedStyle.get_backgroundPositionY";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_backgroundRepeat() -> crate::UnityEngine::UIElements::BackgroundRepeat = "UnityEngine.UIElements.IResolvedStyle.get_backgroundRepeat";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_backgroundSize() -> crate::UnityEngine::UIElements::BackgroundSize = "UnityEngine.UIElements.IResolvedStyle.get_backgroundSize";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_borderBottomColor() -> crate::UnityEngine::Color = "UnityEngine.UIElements.IResolvedStyle.get_borderBottomColor";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_borderBottomLeftRadius() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_borderBottomLeftRadius";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_borderBottomRightRadius() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_borderBottomRightRadius";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_borderBottomWidth() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_borderBottomWidth";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_borderLeftColor() -> crate::UnityEngine::Color = "UnityEngine.UIElements.IResolvedStyle.get_borderLeftColor";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_borderLeftWidth() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_borderLeftWidth";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_borderRightColor() -> crate::UnityEngine::Color = "UnityEngine.UIElements.IResolvedStyle.get_borderRightColor";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_borderRightWidth() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_borderRightWidth";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_borderTopColor() -> crate::UnityEngine::Color = "UnityEngine.UIElements.IResolvedStyle.get_borderTopColor";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_borderTopLeftRadius() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_borderTopLeftRadius";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_borderTopRightRadius() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_borderTopRightRadius";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_borderTopWidth() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_borderTopWidth";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_bottom() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_bottom";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_color() -> crate::UnityEngine::Color = "UnityEngine.UIElements.IResolvedStyle.get_color";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_display() -> crate::UnityEngine::UIElements::DisplayStyle = "UnityEngine.UIElements.IResolvedStyle.get_display";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_filter() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::FilterFunction>> = "UnityEngine.UIElements.IResolvedStyle.get_filter";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_flexBasis() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IResolvedStyle.get_flexBasis";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_flexDirection() -> crate::UnityEngine::UIElements::FlexDirection = "UnityEngine.UIElements.IResolvedStyle.get_flexDirection";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_flexGrow() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_flexGrow";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_flexShrink() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_flexShrink";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_flexWrap() -> crate::UnityEngine::UIElements::Wrap = "UnityEngine.UIElements.IResolvedStyle.get_flexWrap";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_fontSize() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_fontSize";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_height() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_height";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_justifyContent() -> crate::UnityEngine::UIElements::Justify = "UnityEngine.UIElements.IResolvedStyle.get_justifyContent";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_left() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_left";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_letterSpacing() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_letterSpacing";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_marginBottom() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_marginBottom";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_marginLeft() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_marginLeft";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_marginRight() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_marginRight";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_marginTop() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_marginTop";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_maxHeight() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IResolvedStyle.get_maxHeight";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_maxWidth() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IResolvedStyle.get_maxWidth";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_minHeight() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IResolvedStyle.get_minHeight";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_minWidth() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IResolvedStyle.get_minWidth";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_opacity() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_opacity";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_paddingBottom() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_paddingBottom";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_paddingLeft() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_paddingLeft";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_paddingRight() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_paddingRight";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_paddingTop() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_paddingTop";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_position() -> crate::UnityEngine::UIElements::Position = "UnityEngine.UIElements.IResolvedStyle.get_position";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_right() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_right";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_rotate() -> crate::UnityEngine::UIElements::Rotate = "UnityEngine.UIElements.IResolvedStyle.get_rotate";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_scale() -> crate::UnityEngine::UIElements::Scale = "UnityEngine.UIElements.IResolvedStyle.get_scale";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_textOverflow() -> crate::UnityEngine::UIElements::TextOverflow = "UnityEngine.UIElements.IResolvedStyle.get_textOverflow";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_top() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_top";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_transformOrigin() -> crate::UnityEngine::Vector3 = "UnityEngine.UIElements.IResolvedStyle.get_transformOrigin";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_transitionDelay() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::TimeValue>> = "UnityEngine.UIElements.IResolvedStyle.get_transitionDelay";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_transitionDuration() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::TimeValue>> = "UnityEngine.UIElements.IResolvedStyle.get_transitionDuration";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_transitionProperty() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::StylePropertyName>> = "UnityEngine.UIElements.IResolvedStyle.get_transitionProperty";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_transitionTimingFunction() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::EasingFunction>> = "UnityEngine.UIElements.IResolvedStyle.get_transitionTimingFunction";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_translate() -> crate::UnityEngine::Vector3 = "UnityEngine.UIElements.IResolvedStyle.get_translate";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unityBackgroundImageTintColor() -> crate::UnityEngine::Color = "UnityEngine.UIElements.IResolvedStyle.get_unityBackgroundImageTintColor";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unityEditorTextRenderingMode() -> crate::UnityEngine::UIElements::EditorTextRenderingMode = "UnityEngine.UIElements.IResolvedStyle.get_unityEditorTextRenderingMode";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unityFont() -> __il::Gc<crate::UnityEngine::Font> = "UnityEngine.UIElements.IResolvedStyle.get_unityFont";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unityFontDefinition() -> crate::UnityEngine::UIElements::FontDefinition = "UnityEngine.UIElements.IResolvedStyle.get_unityFontDefinition";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unityFontStyleAndWeight() -> crate::UnityEngine::FontStyle = "UnityEngine.UIElements.IResolvedStyle.get_unityFontStyleAndWeight";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unityMaterial() -> crate::UnityEngine::UIElements::MaterialDefinition = "UnityEngine.UIElements.IResolvedStyle.get_unityMaterial";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unityParagraphSpacing() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_unityParagraphSpacing";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unitySliceBottom() -> i32 = "UnityEngine.UIElements.IResolvedStyle.get_unitySliceBottom";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unitySliceLeft() -> i32 = "UnityEngine.UIElements.IResolvedStyle.get_unitySliceLeft";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unitySliceRight() -> i32 = "UnityEngine.UIElements.IResolvedStyle.get_unitySliceRight";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unitySliceScale() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_unitySliceScale";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unitySliceTop() -> i32 = "UnityEngine.UIElements.IResolvedStyle.get_unitySliceTop";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unitySliceType() -> crate::UnityEngine::UIElements::SliceType = "UnityEngine.UIElements.IResolvedStyle.get_unitySliceType";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unityTextAlign() -> crate::UnityEngine::TextAnchor = "UnityEngine.UIElements.IResolvedStyle.get_unityTextAlign";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unityTextGenerator() -> crate::UnityEngine::TextGeneratorType = "UnityEngine.UIElements.IResolvedStyle.get_unityTextGenerator";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unityTextOutlineColor() -> crate::UnityEngine::Color = "UnityEngine.UIElements.IResolvedStyle.get_unityTextOutlineColor";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unityTextOutlineWidth() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_unityTextOutlineWidth";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_unityTextOverflowPosition() -> crate::UnityEngine::UIElements::TextOverflowPosition = "UnityEngine.UIElements.IResolvedStyle.get_unityTextOverflowPosition";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_visibility() -> crate::UnityEngine::UIElements::Visibility = "UnityEngine.UIElements.IResolvedStyle.get_visibility";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_whiteSpace() -> crate::UnityEngine::UIElements::WhiteSpace = "UnityEngine.UIElements.IResolvedStyle.get_whiteSpace";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_width() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_width";
            inst fn UnityEngine_UIElements_IResolvedStyle_get_wordSpacing() -> f32 = "UnityEngine.UIElements.IResolvedStyle.get_wordSpacing";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_CancelAllAnimations() = "UnityEngine.UIElements.IStylePropertyAnimations.CancelAllAnimations";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_CancelAnimation(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) = "UnityEngine.UIElements.IStylePropertyAnimations.CancelAnimation";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_GetAllAnimations(outPropertyIds: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StylePropertyId>>) = "UnityEngine.UIElements.IStylePropertyAnimations.GetAllAnimations";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_StartEnum(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: i32, to: i32, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.StartEnum";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_BackgroundPosition_BackgroundPosition13(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::BackgroundPosition, to: crate::UnityEngine::UIElements::BackgroundPosition, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_BackgroundRepeat_BackgroundRepeat14(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::BackgroundRepeat, to: crate::UnityEngine::UIElements::BackgroundRepeat, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_BackgroundSize_BackgroundSize15(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::BackgroundSize, to: crate::UnityEngine::UIElements::BackgroundSize, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_Background_Background4(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::Background, to: crate::UnityEngine::UIElements::Background, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_Color_Color3(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::Color, to: crate::UnityEngine::Color, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_FontDefinition_FontDefinition5(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::FontDefinition, to: crate::UnityEngine::UIElements::FontDefinition, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_Font_Font6(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: __il::Gc<crate::UnityEngine::Font>, to: __il::Gc<crate::UnityEngine::Font>, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_Length_Length2(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::Length, to: crate::UnityEngine::UIElements::Length, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_List_1_List_1_16(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, to: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_MaterialDefinition_MaterialDefinition17(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::MaterialDefinition, to: crate::UnityEngine::UIElements::MaterialDefinition, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_Ratio_Ratio11(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::Ratio, to: crate::UnityEngine::UIElements::Ratio, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_Rotate_Rotate10(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::Rotate, to: crate::UnityEngine::UIElements::Rotate, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_Scale_Scale8(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::Scale, to: crate::UnityEngine::UIElements::Scale, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_TextShadow_TextShadow7(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::TextShadow, to: crate::UnityEngine::UIElements::TextShadow, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_TransformOrigin_TransformOrigin12(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::TransformOrigin, to: crate::UnityEngine::UIElements::TransformOrigin, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_Translate_Translate9(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::Translate, to: crate::UnityEngine::UIElements::Translate, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_f32_f32_0(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: f32, to: f32, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_Start_i32_i32_1(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: i32, to: i32, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "UnityEngine.UIElements.IStylePropertyAnimations.Start";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_UpdateAnimation(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) = "UnityEngine.UIElements.IStylePropertyAnimations.UpdateAnimation";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_get_completedAnimationCount() -> i32 = "UnityEngine.UIElements.IStylePropertyAnimations.get_completedAnimationCount";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_get_runningAnimationCount() -> i32 = "UnityEngine.UIElements.IStylePropertyAnimations.get_runningAnimationCount";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_set_completedAnimationCount(value: i32) = "UnityEngine.UIElements.IStylePropertyAnimations.set_completedAnimationCount";
            inst fn UnityEngine_UIElements_IStylePropertyAnimations_set_runningAnimationCount(value: i32) = "UnityEngine.UIElements.IStylePropertyAnimations.set_runningAnimationCount";
            inst fn UnityEngine_UIElements_IVisualElementScheduler_Execute_Action1(updateEvent: __il::Gc<crate::System::Action>) -> __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem> = "UnityEngine.UIElements.IVisualElementScheduler.Execute";
            inst fn UnityEngine_UIElements_IVisualElementScheduler_Execute_Action_1_0(timerUpdateEvent: __il::Gc<crate::System::Action_1<crate::UnityEngine::UIElements::TimerState>>) -> __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem> = "UnityEngine.UIElements.IVisualElementScheduler.Execute";
            inst fn UnregisterAnimation(anim: __il::Gc<crate::UnityEngine::UIElements::Experimental::IValueAnimationUpdate>);
            inst fn UnregisterRunningAnimations();
            inst fn UpdateBoundingBox();
            inst fn UpdateBounds3D();
            inst fn UpdateCursorStyle(eventType: i64);
            inst fn UpdateEventInterestParentCategories();
            inst fn UpdateEventInterestSelfCategories();
            inst fn UpdateHoverPseudoState();
            inst fn UpdateHoverPseudoStateAfterCaptureChange(pointerId: i32);
            inst fn UpdatePointerCaptureFlag();
            inst fn UpdateWorldBoundingBox();
            inst fn UpdateWorldTransform();
            inst fn UpdateWorldTransformInverse();
            inst fn WillChangePanel(destinationPanel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn _CalculateConservativeBounds_g__IsNaN_780_0(v: crate::UnityEngine::Vector3) -> bool = "<CalculateConservativeBounds>g__IsNaN|780_0";
            inst fn _ctor() = ".ctor";
            inst fn get_Item(key: i32) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_areAncestorsAndSelfDisplayed() -> bool;
            inst fn get_boundingBox() -> crate::UnityEngine::Rect;
            inst fn get_boundingBoxDirtiedSinceLastLayoutPass() -> bool;
            inst fn get_boundingBoxInParentSpace() -> crate::UnityEngine::Rect;
            inst fn get_boundingBoxWithoutNested() -> crate::UnityEngine::Rect;
            virtual(18) fn get_canGrabFocus() -> bool;
            inst fn get_childCount() -> i32;
            inst fn get_classList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_computedStyle() -> crate::UnityEngine::UIElements::ComputedStyle as __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>;
            inst fn get_containedPointerIds() -> i32;
            virtual(138) fn get_contentContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_contentRect() -> crate::UnityEngine::Rect;
            inst fn get_customStyle() -> __il::Gc<crate::UnityEngine::UIElements::ICustomStyle>;
            inst fn get_dataSource() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_dataSourcePath() -> crate::Unity::Properties::PropertyPath;
            inst fn get_disableClipping() -> bool;
            inst fn get_disablePlayModeTint() -> bool;
            inst fn get_disableRendering() -> bool;
            inst fn get_elementPanel() -> __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>;
            inst fn get_enableViewDataPersistence() -> bool;
            inst fn get_enabledInHierarchy() -> bool;
            inst fn get_enabledSelf() -> bool;
            inst fn get_eventInterestParentCategories() -> i32;
            inst fn get_experimental() -> __il::Gc<crate::UnityEngine::UIElements::IExperimentalFeatures>;
            inst fn get_flags() -> crate::UnityEngine::UIElements::VisualElementFlags;
            virtual(15) fn get_focusController() -> __il::Gc<crate::UnityEngine::UIElements::FocusController>;
            inst fn get_fullTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_generateVisualContent() -> __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_has3DRotation() -> bool;
            inst fn get_has3DTransform() -> bool;
            inst fn get_has3DTranslation() -> bool;
            inst fn get_hasCompletedAnimations() -> bool;
            inst fn get_hasDefaultRotationAndScale() -> bool;
            inst fn get_hasInlineStyle() -> bool;
            inst fn get_hasOneOrMorePointerCaptures() -> bool;
            inst fn get_hasRunningAnimations() -> bool;
            inst fn get_hasSize() -> bool;
            inst fn get_hierarchy() -> crate::UnityEngine::UIElements::VisualElement_Hierarchy;
            inst fn get_isBoundingBoxDirty() -> bool;
            inst fn get_isCompositeRoot() -> bool;
            inst fn get_isDataSourcePathEmpty() -> bool;
            inst fn get_isEventInterestParentCategoriesDirty() -> bool;
            inst fn get_isLayoutManual() -> bool;
            inst fn get_isLocalBounds3DDirty() -> bool;
            inst fn get_isLocalBoundsWithoutNested3DDirty() -> bool;
            inst fn get_isParentEnabledInHierarchy() -> bool;
            inst fn get_isRootVisualContainer() -> bool;
            inst fn get_isWorldBoundingBoxOrDependenciesDirty() -> bool;
            inst fn get_isWorldSpaceRootUIDocument() -> bool;
            inst fn get_isWorldTransformDirty() -> bool;
            inst fn get_isWorldTransformInverseOrDependenciesDirty() -> bool;
            inst fn get_languageDirection() -> crate::UnityEngine::UIElements::LanguageDirection;
            inst fn get_layout() -> crate::UnityEngine::Rect;
            inst fn get_layoutNode() -> crate::UnityEngine::UIElements::Layout::LayoutNode as __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutNode>;
            inst fn get_layoutPosition() -> crate::UnityEngine::Vector2;
            inst fn get_layoutSize() -> crate::UnityEngine::Vector2;
            inst fn get_localBound() -> crate::UnityEngine::Rect;
            inst fn get_localBounds3D() -> crate::UnityEngine::Bounds;
            inst fn get_localBounds3DWithoutNested3D() -> crate::UnityEngine::Bounds;
            inst fn get_localBoundsPicking3D() -> crate::UnityEngine::Bounds;
            inst fn get_localLanguageDirection() -> crate::UnityEngine::UIElements::LanguageDirection;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_needs3DBounds() -> bool;
            inst fn get_nextParentWithEventInterests() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_paddingRect() -> crate::UnityEngine::Rect;
            inst fn get_panel() -> __il::Gc<crate::UnityEngine::UIElements::IPanel>;
            inst fn get_parent() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_pickingMode() -> crate::UnityEngine::UIElements::PickingMode;
            inst fn get_playModeTintColor() -> crate::UnityEngine::Color;
            inst fn get_positionWithLayout() -> crate::UnityEngine::Vector3;
            inst fn get_pseudoStates() -> crate::UnityEngine::UIElements::PseudoStates;
            inst fn get_receivesHierarchyGeometryChangedEvents() -> bool;
            inst fn get_rect() -> crate::UnityEngine::Rect;
            inst fn get_renderHints() -> crate::UnityEngine::UIElements::RenderHints;
            inst fn get_requireMeasureFunction() -> bool;
            inst fn get_resolvedStyle() -> __il::Gc<crate::UnityEngine::UIElements::IResolvedStyle>;
            inst fn get_scaledPixelsPerPoint() -> f32;
            inst fn get_scaledPixelsPerPoint_noChecks() -> f32;
            inst fn get_schedule() -> __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduler>;
            inst fn get_style() -> __il::Gc<crate::UnityEngine::UIElements::IStyle>;
            inst fn get_styleAnimation() -> __il::Gc<crate::UnityEngine::UIElements::IStylePropertyAnimations>;
            inst fn get_styleInitialized() -> bool;
            inst fn get_styleSheets() -> crate::UnityEngine::UIElements::VisualElementStyleSheetSet;
            inst fn get_tooltip() -> __il::Gc<__il::Il2CppString>;
            inst fn get_typeData() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement_TypeData>;
            inst fn get_typeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_usageHints() -> crate::UnityEngine::UIElements::UsageHints;
            inst fn get_useRenderTexture() -> bool;
            inst fn get_userData() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_viewDataKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_visible() -> bool;
            inst fn get_visualTreeAssetSource() -> __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>;
            inst fn get_worldBound() -> crate::UnityEngine::Rect;
            inst fn get_worldBoundingBox() -> crate::UnityEngine::Rect;
            inst fn get_worldClip() -> crate::UnityEngine::Rect;
            inst fn get_worldTransform() -> crate::UnityEngine::Matrix4x4;
            inst fn get_worldTransformInverse() -> crate::UnityEngine::Matrix4x4 as __il::ByRefMut<crate::UnityEngine::Matrix4x4>;
            inst fn get_worldTransformRef() -> crate::UnityEngine::Matrix4x4 as __il::ByRefMut<crate::UnityEngine::Matrix4x4>;
            inst fn set_areAncestorsAndSelfDisplayed(value: bool);
            inst fn set_boundingBoxDirtiedSinceLastLayoutPass(value: bool);
            inst fn set_containedPointerIds(value: i32);
            inst fn set_dataSource(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_dataSourcePath(value: crate::Unity::Properties::PropertyPath);
            inst fn set_disableClipping(value: bool);
            inst fn set_disablePlayModeTint(value: bool);
            inst fn set_disableRendering(value: bool);
            inst fn set_elementPanel(value: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn set_enabledSelf(value: bool);
            inst fn set_flags(value: crate::UnityEngine::UIElements::VisualElementFlags);
            inst fn set_generateVisualContent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_hasOneOrMorePointerCaptures(value: bool);
            inst fn set_isBoundingBoxDirty(value: bool);
            inst fn set_isCompositeRoot(value: bool);
            inst fn set_isEventInterestParentCategoriesDirty(value: bool);
            inst fn set_isLayoutManual(value: bool);
            inst fn set_isLocalBounds3DDirty(value: bool);
            inst fn set_isLocalBoundsWithoutNested3DDirty(value: bool);
            inst fn set_isWorldBoundingBoxDirty(value: bool);
            inst fn set_isWorldSpaceRootUIDocument(value: bool);
            inst fn set_isWorldTransformDirty(value: bool);
            inst fn set_isWorldTransformInverseDirty(value: bool);
            inst fn set_languageDirection(value: crate::UnityEngine::UIElements::LanguageDirection);
            inst fn set_layout(value: crate::UnityEngine::Rect);
            inst fn set_localLanguageDirection(value: crate::UnityEngine::UIElements::LanguageDirection);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_needs3DBounds(value: bool);
            inst fn set_pickingMode(value: crate::UnityEngine::UIElements::PickingMode);
            inst fn set_pseudoStates(value: crate::UnityEngine::UIElements::PseudoStates);
            inst fn set_receivesHierarchyGeometryChangedEvents(value: bool);
            inst fn set_renderHints(value: crate::UnityEngine::UIElements::RenderHints);
            inst fn set_requireMeasureFunction(value: bool);
            inst fn set_styleInitialized(value: bool);
            inst fn set_tooltip(value: __il::Gc<__il::Il2CppString>);
            inst fn set_usageHints(value: crate::UnityEngine::UIElements::UsageHints);
            inst fn set_userData(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_viewDataKey(value: __il::Gc<__il::Il2CppString>);
            inst fn set_visible(value: bool);
            inst fn set_visualTreeAssetSource(value: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElement+BaseVisualElementScheduledItem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElement/BaseVisualElementScheduledItem", feature = "UnityEngine+UIElements+VisualElement+BaseVisualElementScheduledItem")]
    class VisualElement_BaseVisualElementScheduledItem: crate::UnityEngine::UIElements::ScheduledItem, contract = VisualElement_BaseVisualElementScheduledItem_Methods {
        implements {
            crate::UnityEngine::UIElements::IVisualElementScheduledItem,
        }
        fields {
            pub _element_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub scheduler: __il::Gc<crate::UnityEngine::UIElements::TimerEventScheduler>,
            pub _isActive_k__BackingField: bool,
            pub _isDetaching_k__BackingField: bool,
            pub m_OnAttachToPanelCallback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::AttachToPanelEvent>>>,
            pub m_OnDetachFromPanelCallback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>>>,
        }
        methods {
            inst fn CanBeActivated() -> bool;
            inst fn Every(intervalMs: i64) -> __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>;
            inst fn ExecuteLater(delayMs: i64);
            ctor fn New(handler: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn OnElementAttachToPanelCallback(evt: __il::Gc<crate::UnityEngine::UIElements::AttachToPanelEvent>);
            inst fn OnElementDetachFromPanelCallback(evt: __il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>);
            virtual(5) fn OnItemUnscheduled();
            inst fn OnPanelActivate();
            inst fn OnPanelDeactivate();
            inst fn Pause();
            inst fn Resume();
            inst fn SendActivation();
            inst fn SendDeactivation();
            inst fn SetActive(action: bool);
            inst fn StartingIn(delayMs: i64) -> __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>;
            inst fn Until(stopCondition: __il::Gc<crate::System::Func_1<bool>>) -> __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>;
            inst fn _ctor(handler: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = ".ctor";
            inst fn get_element() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_isActive() -> bool;
            inst fn get_isDetaching() -> bool;
            inst fn get_isScheduled() -> bool;
            inst fn set_element(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_isActive(value: bool);
            inst fn set_isDetaching(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElement+CustomStyleAccess")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElement/CustomStyleAccess", feature = "UnityEngine+UIElements+VisualElement+CustomStyleAccess")]
    class VisualElement_CustomStyleAccess: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::ICustomStyle,
        }
        fields {
            pub m_CustomProperties: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue>>,
            pub m_DpiScaling: f32,
        }
        methods {
            static fn LogCustomPropertyWarning(propertyName: __il::Gc<__il::Il2CppString>, valueType: crate::UnityEngine::UIElements::StyleValueType, customProp: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue);
            ctor fn New();
            inst fn SetContext(customProperties: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue>>, dpiScaling: f32);
            inst fn TryGetValue_CustomStyleProperty_1_ByRefMut0(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<f32>, value: __il::ByRefMut<f32>) -> bool = "TryGetValue";
            inst fn TryGetValue_CustomStyleProperty_1_ByRefMut1(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<i32>, value: __il::ByRefMut<i32>) -> bool = "TryGetValue";
            inst fn TryGetValue_CustomStyleProperty_1_ByRefMut2(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<crate::UnityEngine::Color>, value: __il::ByRefMut<crate::UnityEngine::Color>) -> bool = "TryGetValue";
            inst fn TryGetValue_CustomStyleProperty_1_ByRefMut3(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<__il::Gc<crate::UnityEngine::Texture2D>>, value: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>) -> bool = "TryGetValue";
            inst fn TryGetValue_CustomStyleProperty_1_ByRefMut4(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<__il::Gc<crate::UnityEngine::Sprite>>, value: __il::ByRefMut<__il::Gc<crate::UnityEngine::Sprite>>) -> bool = "TryGetValue";
            inst fn TryGetValue_CustomStyleProperty_1_ByRefMut5(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<__il::Gc<crate::UnityEngine::UIElements::VectorImage>>, value: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::VectorImage>>) -> bool = "TryGetValue";
            inst fn TryGetValue_CustomStyleProperty_1_ByRefMut6(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<__il::Gc<__il::Il2CppString>>, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool = "TryGetValue";
            inst fn TryGetValue_Il2CppString_StyleValueType_ByRefMut7(propertyName: __il::Gc<__il::Il2CppString>, valueType: crate::UnityEngine::UIElements::StyleValueType, customProp: __il::ByRefMut<crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue>) -> bool = "TryGetValue";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElement+Hierarchy")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElement/Hierarchy", feature = "UnityEngine+UIElements+VisualElement+Hierarchy")]
    struct VisualElement_Hierarchy {
        fields {
            pub m_Owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        consts {
            k_InvalidHierarchyChangeMsg: &'static str = "Cannot modify VisualElement hierarchy during layout calculation";
        }
        methods {
            inst fn Add(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn BringToFront(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn Children() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn Clear();
            inst fn ElementAt(index: i32) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_VisualElement_Hierarchy0(other: crate::UnityEngine::UIElements::VisualElement_Hierarchy) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IndexOf(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> i32;
            inst fn Insert(index: i32, child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn MoveChildElement(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, currentIndex: i32, nextIndex: i32);
            inst fn PlaceBehind(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, over: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn PutChildAtIndex(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, index: i32);
            inst fn ReleaseChildList();
            inst fn Remove(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn RemoveAt(index: i32);
            inst fn RemoveChildAtIndex(index: i32);
            inst fn SendToBack(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn SetParent(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn _ctor(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = ".ctor";
            inst fn get_Item(key: i32) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_childCount() -> i32;
            inst fn get_children() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_parent() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            static fn op_Equality(x: crate::UnityEngine::UIElements::VisualElement_Hierarchy, y: crate::UnityEngine::UIElements::VisualElement_Hierarchy) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElement+MeasureMode")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElement/MeasureMode")]
    enum VisualElement_MeasureMode: i32 {
        Undefined = 0i32,
        Exactly = 1i32,
        AtMost = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElement+SimpleScheduledItem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElement/SimpleScheduledItem", feature = "UnityEngine+UIElements+VisualElement+SimpleScheduledItem")]
    class VisualElement_SimpleScheduledItem: crate::UnityEngine::UIElements::VisualElement_VisualElementScheduledItem_1<__il::Gc<crate::System::Action>> {
        methods {
            ctor fn New(handler: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, updateEvent: __il::Gc<crate::System::Action>);
            virtual(4) fn PerformTimerUpdate(state: crate::UnityEngine::UIElements::TimerState);
            inst fn _ctor(handler: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, updateEvent: __il::Gc<crate::System::Action>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElement+TimerStateScheduledItem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElement/TimerStateScheduledItem", feature = "UnityEngine+UIElements+VisualElement+TimerStateScheduledItem")]
    class VisualElement_TimerStateScheduledItem: crate::UnityEngine::UIElements::VisualElement_VisualElementScheduledItem_1<__il::Gc<crate::System::Action_1<crate::UnityEngine::UIElements::TimerState>>> {
        methods {
            ctor fn New(handler: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, updateEvent: __il::Gc<crate::System::Action_1<crate::UnityEngine::UIElements::TimerState>>);
            virtual(4) fn PerformTimerUpdate(state: crate::UnityEngine::UIElements::TimerState);
            inst fn _ctor(handler: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, updateEvent: __il::Gc<crate::System::Action_1<crate::UnityEngine::UIElements::TimerState>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElement+TypeData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElement/TypeData", feature = "UnityEngine+UIElements+VisualElement+TypeData")]
    class VisualElement_TypeData: __il::Il2CppObject {
        fields {
            pub _type_k__BackingField: __il::Gc<crate::System::Type>,
            pub m_FullTypeName: __il::Gc<__il::Il2CppString>,
            pub m_TypeName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_fullTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_type() -> __il::Gc<crate::System::Type>;
            inst fn get_typeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElement+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElement/UxmlFactory", feature = "UnityEngine+UIElements+VisualElement+UxmlFactory")]
    class VisualElement_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, __il::Gc<crate::UnityEngine::UIElements::VisualElement_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElement+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElement/UxmlTraits", feature = "UnityEngine+UIElements+VisualElement+UxmlTraits")]
    class VisualElement_UxmlTraits: crate::UnityEngine::UIElements::UxmlTraits {
        fields {
            pub m_Name: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_EnabledSelf: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_ViewDataKey: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_PickingMode: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::PickingMode>>,
            pub m_Tooltip: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_UsageHints: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::UsageHints>>,
            pub _focusIndex_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_TabIndex: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub _focusable_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_Class: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_ContentContainer: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_Style: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_DataSource: __il::Gc<crate::UnityEngine::UIElements::UxmlAssetAttributeDescription_1<__il::Gc<crate::UnityEngine::Object>>>,
            pub m_DataSourcePath: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_focusIndex() -> __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>;
            inst fn get_focusable() -> __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElement+VisualElementScheduledItem_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElement/VisualElementScheduledItem`1", feature = "UnityEngine+UIElements+VisualElement+VisualElementScheduledItem_1")]
    class VisualElement_VisualElementScheduledItem_1<ActionType>: crate::UnityEngine::UIElements::VisualElement_BaseVisualElementScheduledItem, contract = VisualElement_VisualElementScheduledItem_1_Methods {
        fields {
            pub updateEvent: ActionType,
        }
        methods {
            ctor fn New(handler: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, upEvent: ActionType);
            inst fn _ctor(handler: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, upEvent: ActionType) = ".ctor";
        }
    }
}
