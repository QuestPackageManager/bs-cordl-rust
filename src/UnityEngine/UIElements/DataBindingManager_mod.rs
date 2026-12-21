use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataBindingManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager", feature = "UnityEngine+UIElements+DataBindingManager")]
    class DataBindingManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_BindingDataLocalPool: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>>>,
            pub m_LogLevel: crate::System::Nullable_1<crate::UnityEngine::UIElements::BindingLogLevel>,
            pub m_Panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>,
            pub m_DataSourceTracker: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker>,
            pub m_BindingsTracker: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_HierarchyBindingTracker>,
            pub m_DetectedChangesFromUI: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::DataBindingManager_ChangesFromUI>>,
            pub m_IgnoreUIChangesData: crate::UnityEngine::UIElements::DataBindingManager_IgnoreUIChangesData,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+DataBindingManager+BindingData")]
            pub BindingData = crate::UnityEngine::UIElements::DataBindingManager_BindingData;
            #[cfg(feature = "UnityEngine+UIElements+DataBindingManager+BindingDataCollection")]
            pub BindingDataCollection = crate::UnityEngine::UIElements::DataBindingManager_BindingDataCollection;
            #[cfg(feature = "UnityEngine+UIElements+DataBindingManager+BindingRequest")]
            pub BindingRequest = crate::UnityEngine::UIElements::DataBindingManager_BindingRequest;
            #[cfg(feature = "UnityEngine+UIElements+DataBindingManager+ChangesFromUI")]
            pub ChangesFromUI = crate::UnityEngine::UIElements::DataBindingManager_ChangesFromUI;
            #[cfg(feature = "UnityEngine+UIElements+DataBindingManager+HierarchyBindingTracker")]
            pub HierarchyBindingTracker = crate::UnityEngine::UIElements::DataBindingManager_HierarchyBindingTracker;
            #[cfg(feature = "UnityEngine+UIElements+DataBindingManager+HierarchyDataSourceTracker")]
            pub HierarchyDataSourceTracker = crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker;
            #[cfg(feature = "UnityEngine+UIElements+DataBindingManager+IgnoreUIChangesData")]
            pub IgnoreUIChangesData = crate::UnityEngine::UIElements::DataBindingManager_IgnoreUIChangesData;
            #[cfg(feature = "UnityEngine+UIElements+DataBindingManager+IgnoreUIChangesScope")]
            pub IgnoreUIChangesScope = crate::UnityEngine::UIElements::DataBindingManager_IgnoreUIChangesScope;
        }
        methods {
            static fn AnyPendingBindingRequests(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            inst fn CacheSourceBindingResult(bindingData: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>, result: crate::UnityEngine::UIElements::BindingResult);
            inst fn CacheUIBindingResult(bindingData: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>, result: crate::UnityEngine::UIElements::BindingResult);
            inst fn ClearAllBindings(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn ClearChangesFromSource(dataSource: __il::Gc<__il::Il2CppObject>);
            inst fn ClearSourceCache();
            static fn CreateBindingRequest(target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingId: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, binding: __il::Gc<crate::UnityEngine::UIElements::Binding>, isTransferring: bool);
            inst fn DirtyBindingOrder();
            inst fn Dispose();
            inst fn GetBindingData(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>>>;
            inst fn GetBoundElements() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn GetBoundElementsCount() -> i32;
            inst fn GetChangedDetectedFromSource(dataSource: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::Unity::Properties::PropertyPath>>;
            inst fn GetChangedDetectedFromUI() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::DataBindingManager_ChangesFromUI>>;
            inst fn GetPooledBindingData(target: crate::UnityEngine::UIElements::BindingTarget, binding: __il::Gc<crate::UnityEngine::UIElements::Binding>) -> __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>;
            inst fn GetResolvedDataSourceContext(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingData: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>) -> crate::UnityEngine::UIElements::DataSourceContext;
            inst fn GetTrackedDataSourcesCount() -> i32;
            inst fn IgnoreChangesScope(target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingId: crate::UnityEngine::UIElements::BindingId, binding: __il::Gc<crate::UnityEngine::UIElements::Binding>) -> crate::UnityEngine::UIElements::DataBindingManager_IgnoreUIChangesScope;
            inst fn InvalidateCachedDataSource(addedOrMovedElements: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, removedElements: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            ctor fn New(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn ProcessBindingRequests(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn RegisterBinding(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingId: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, binding: __il::Gc<crate::UnityEngine::UIElements::Binding>);
            inst fn ReleasePoolBindingData(data: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>);
            inst fn ResetLogLevel();
            inst fn TrackDataSource(previous: __il::Gc<__il::Il2CppObject>, current: __il::Gc<__il::Il2CppObject>);
            inst fn TransferBindingRequests(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn TryGetBindingData(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingId: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, bindingData: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>>) -> bool;
            static fn TryGetBindingRequest(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingId: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, binding: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::Binding>>) -> bool;
            inst fn TryGetLastSourceBindingResult(bindingData: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>, result: __il::ByRefMut<crate::UnityEngine::UIElements::BindingResult>) -> bool;
            inst fn TryGetLastUIBindingResult(bindingData: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>, result: __il::ByRefMut<crate::UnityEngine::UIElements::BindingResult>) -> bool;
            inst fn TryGetLastVersion(source: __il::Gc<__il::Il2CppObject>, version: __il::ByRefMut<i64>) -> bool;
            inst fn UnregisterBinding(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingId: __il::ByRef<crate::UnityEngine::UIElements::BindingId>);
            inst fn UpdateVersion(source: __il::Gc<__il::Il2CppObject>, version: i64);
            inst fn _ctor(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>) = ".ctor";
            inst fn get_logLevel() -> crate::UnityEngine::UIElements::BindingLogLevel;
            inst fn set_logLevel(value: crate::UnityEngine::UIElements::BindingLogLevel);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataBindingManager+BindingData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager/BindingData", feature = "UnityEngine+UIElements+DataBindingManager+BindingData")]
    class DataBindingManager_BindingData: __il::Il2CppObject {
        fields {
            pub version: i64,
            pub target: crate::UnityEngine::UIElements::BindingTarget,
            pub binding: __il::Gc<crate::UnityEngine::UIElements::Binding>,
            pub m_LastContext: crate::UnityEngine::UIElements::DataSourceContext,
            pub _localDataSource_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub m_SourceToUILastUpdate: crate::System::Nullable_1<crate::UnityEngine::UIElements::BindingResult>,
            pub m_UIToSourceLastUpdate: crate::System::Nullable_1<crate::UnityEngine::UIElements::BindingResult>,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_localDataSource() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_context(value: crate::UnityEngine::UIElements::DataSourceContext);
            inst fn set_localDataSource(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataBindingManager+BindingDataCollection")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager/BindingDataCollection", feature = "UnityEngine+UIElements+DataBindingManager+BindingDataCollection")]
    struct DataBindingManager_BindingDataCollection {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_BindingPerId: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::UIElements::BindingId, __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>>>,
            pub m_Bindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>>>,
        }
        methods {
            inst fn AddBindingData(bindingData: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>);
            static fn Create() -> crate::UnityEngine::UIElements::DataBindingManager_BindingDataCollection;
            inst fn Dispose();
            inst fn GetBindingCount() -> i32;
            inst fn GetBindings() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>>>;
            inst fn RemoveBindingData(bindingData: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>) -> bool;
            inst fn TryGetBindingData(bindingId: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, data: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataBindingManager+BindingRequest")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager/BindingRequest", feature = "UnityEngine+UIElements+DataBindingManager+BindingRequest")]
    struct DataBindingManager_BindingRequest {
        fields {
            pub bindingId: crate::UnityEngine::UIElements::BindingId,
            pub binding: __il::Gc<crate::UnityEngine::UIElements::Binding>,
            pub shouldProcess: bool,
        }
        methods {
            inst fn CancelRequest() -> crate::UnityEngine::UIElements::DataBindingManager_BindingRequest;
            inst fn _ctor(bindingId: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, binding: __il::Gc<crate::UnityEngine::UIElements::Binding>, shouldProcess: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataBindingManager+ChangesFromUI")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager/ChangesFromUI", feature = "UnityEngine+UIElements+DataBindingManager+ChangesFromUI")]
    struct DataBindingManager_ChangesFromUI {
        fields {
            pub version: i64,
            pub binding: __il::Gc<crate::UnityEngine::UIElements::Binding>,
            pub bindingData: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>,
        }
        methods {
            inst fn _ctor(bindingData: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>) = ".ctor";
            inst fn get_IsValid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataBindingManager+HierarchyBindingTracker")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager/HierarchyBindingTracker", feature = "UnityEngine+UIElements+DataBindingManager+HierarchyBindingTracker")]
    class DataBindingManager_HierarchyBindingTracker: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>,
            pub m_BindingSorter: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_HierarchyBindingTracker_HierarchicalBindingsSorter>,
            pub m_BindingDataPerElement: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, crate::UnityEngine::UIElements::DataBindingManager_BindingDataCollection>>,
            pub m_BoundElements: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_OrderedBindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_IsDirty: bool,
            pub m_OnPropertyChanged: __il::Gc<crate::UnityEngine::UIElements::EventCallback_2<__il::Gc<crate::UnityEngine::UIElements::PropertyChangedEvent>, __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, crate::UnityEngine::UIElements::DataBindingManager_BindingDataCollection>>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+DataBindingManager+HierarchyBindingTracker+HierarchicalBindingsSorter")]
            pub HierarchicalBindingsSorter = crate::UnityEngine::UIElements::DataBindingManager_HierarchyBindingTracker_HierarchicalBindingsSorter;
        }
        methods {
            inst fn Dispose();
            inst fn GetBoundElements() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn GetTrackedElementsCount() -> i32;
            inst fn IsTrackingElement(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            ctor fn New(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn OnPropertyChanged(evt: __il::Gc<crate::UnityEngine::UIElements::PropertyChangedEvent>, bindingCollection: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, crate::UnityEngine::UIElements::DataBindingManager_BindingDataCollection>>);
            inst fn OrderBindings(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn SetDirty();
            inst fn StartTrackingBinding(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, binding: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>);
            inst fn StopTrackingBinding(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, binding: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>);
            inst fn StopTrackingElement(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn TryGetBindingCollection(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, collection: __il::ByRefMut<crate::UnityEngine::UIElements::DataBindingManager_BindingDataCollection>) -> bool;
            inst fn _ctor(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+DataBindingManager+HierarchyBindingTracker+HierarchicalBindingsSorter"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager/HierarchyBindingTracker/HierarchicalBindingsSorter", feature = "UnityEngine+UIElements+DataBindingManager+HierarchyBindingTracker+HierarchicalBindingsSorter")]
    class DataBindingManager_HierarchyBindingTracker_HierarchicalBindingsSorter: crate::UnityEngine::UIElements::StyleSheets::HierarchyTraversal {
        fields {
            pub _boundElements_k__BackingField: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub _results_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
        }
        methods {
            ctor fn New();
            virtual(5) fn TraverseRecursive(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, depth: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_boundElements() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_results() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn set_boundElements(value: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn set_results(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataBindingManager+HierarchyDataSourceTracker")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager/HierarchyDataSourceTracker", feature = "UnityEngine+UIElements+DataBindingManager+HierarchyDataSourceTracker")]
    class DataBindingManager_HierarchyDataSourceTracker: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_SourceInfosPool: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker_SourceInfo>>>,
            pub m_DataBindingManager: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager>,
            pub m_ResolvedHierarchicalDataSourceContext: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, crate::UnityEngine::UIElements::DataSourceContext>>,
            pub m_BindingRefCount: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::UIElements::Binding>, i32>>,
            pub m_SourceInfos: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppObject>, __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker_SourceInfo>>>,
            pub m_SourcesToRemove: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>,
            pub m_InvalidateResolvedDataSources: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker_InvalidateDataSourcesTraversal>,
            pub m_Handler: __il::Gc<crate::System::EventHandler_1<crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs>>,
            pub m_VisualElementHandler: __il::Gc<crate::UnityEngine::UIElements::EventCallback_2<__il::Gc<crate::UnityEngine::UIElements::PropertyChangedEvent>, __il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+DataBindingManager+HierarchyDataSourceTracker+InvalidateDataSourcesTraversal")]
            pub InvalidateDataSourcesTraversal = crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker_InvalidateDataSourcesTraversal;
            #[cfg(feature = "UnityEngine+UIElements+DataBindingManager+HierarchyDataSourceTracker+ObjectComparer")]
            pub ObjectComparer = crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker_ObjectComparer;
            #[cfg(feature = "UnityEngine+UIElements+DataBindingManager+HierarchyDataSourceTracker+SourceInfo")]
            pub SourceInfo = crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker_SourceInfo;
        }
        methods {
            inst fn ClearChangesFromSource(dataSource: __il::Gc<__il::Il2CppObject>);
            inst fn ClearSourceCache();
            inst fn DecreaseBindingRefCount(bindingData: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>>);
            inst fn DecreaseRefCount(dataSource: __il::Gc<__il::Il2CppObject>);
            inst fn Dispose();
            inst fn GetChangesFromSource(dataSource: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::Unity::Properties::PropertyPath>>;
            inst fn GetHierarchicalDataSourceContext(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> crate::UnityEngine::UIElements::DataSourceContext;
            inst fn GetPooledSourceInfo() -> __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker_SourceInfo>;
            inst fn GetResolvedDataSourceContext(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingData: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>) -> crate::UnityEngine::UIElements::DataSourceContext;
            inst fn GetTrackedDataSourcesCount() -> i32;
            inst fn IncreaseBindingRefCount(bindingData: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>>);
            inst fn IncreaseRefCount(dataSource: __il::Gc<__il::Il2CppObject>);
            inst fn InvalidateCachedDataSource(elements: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, removedElements: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            ctor fn New(manager: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager>);
            inst fn OnVisualElementPropertyChanged(evt: __il::Gc<crate::UnityEngine::UIElements::PropertyChangedEvent>, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn ReleasePooledSourceInfo(info: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker_SourceInfo>);
            inst fn RemoveHierarchyDataSourceContextFromElement(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn TrackPropertyChanges_BindablePropertyChangedEventArgs0(sender: __il::Gc<__il::Il2CppObject>, args: crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs) = "TrackPropertyChanges";
            inst fn TrackPropertyChanges_PropertyPath1(sender: __il::Gc<__il::Il2CppObject>, propertyPath: crate::Unity::Properties::PropertyPath) = "TrackPropertyChanges";
            inst fn TryGetLastVersion(source: __il::Gc<__il::Il2CppObject>, version: __il::ByRefMut<i64>) -> bool;
            inst fn UpdateVersion(source: __il::Gc<__il::Il2CppObject>, version: i64);
            inst fn _ctor(manager: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+DataBindingManager+HierarchyDataSourceTracker+InvalidateDataSourcesTraversal"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager/HierarchyDataSourceTracker/InvalidateDataSourcesTraversal", feature = "UnityEngine+UIElements+DataBindingManager+HierarchyDataSourceTracker+InvalidateDataSourcesTraversal")]
    class DataBindingManager_HierarchyDataSourceTracker_InvalidateDataSourcesTraversal: crate::UnityEngine::UIElements::StyleSheets::HierarchyTraversal {
        fields {
            pub m_DataSourceTracker: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker>,
            pub m_VisitedElements: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
        }
        methods {
            inst fn Invalidate(addedOrMovedElements: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, removedElements: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            ctor fn New(dataSourceTracker: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker>);
            virtual(5) fn TraverseRecursive(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, depth: i32);
            inst fn _ctor(dataSourceTracker: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager_HierarchyDataSourceTracker>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+DataBindingManager+HierarchyDataSourceTracker+ObjectComparer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager/HierarchyDataSourceTracker/ObjectComparer", feature = "UnityEngine+UIElements+DataBindingManager+HierarchyDataSourceTracker+ObjectComparer")]
    class DataBindingManager_HierarchyDataSourceTracker_ObjectComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<__il::Il2CppObject>>,
        }
        methods {
            ctor fn New();
            inst fn System_Collections_Generic_IEqualityComparer_System_Object__Equals(x: __il::Gc<__il::Il2CppObject>, y: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.Generic.IEqualityComparer<System.Object>.Equals";
            inst fn System_Collections_Generic_IEqualityComparer_System_Object__GetHashCode(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.Generic.IEqualityComparer<System.Object>.GetHashCode";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+DataBindingManager+HierarchyDataSourceTracker+SourceInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager/HierarchyDataSourceTracker/SourceInfo", feature = "UnityEngine+UIElements+DataBindingManager+HierarchyDataSourceTracker+SourceInfo")]
    class DataBindingManager_HierarchyDataSourceTracker_SourceInfo: __il::Il2CppObject {
        fields {
            pub m_DetectedChanges: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::Unity::Properties::PropertyPath>>,
            pub _lastVersion_k__BackingField: i64,
            pub _refCount_k__BackingField: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_detectedChanges() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::Unity::Properties::PropertyPath>>;
            inst fn get_detectedChangesNoAlloc() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::Unity::Properties::PropertyPath>>;
            inst fn get_lastVersion() -> i64;
            inst fn get_refCount() -> i32;
            inst fn set_lastVersion(value: i64);
            inst fn set_refCount(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataBindingManager+IgnoreUIChangesData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager/IgnoreUIChangesData", feature = "UnityEngine+UIElements+DataBindingManager+IgnoreUIChangesData")]
    struct DataBindingManager_IgnoreUIChangesData {
        fields {
            pub element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub binding: __il::Gc<crate::UnityEngine::UIElements::Binding>,
            pub bindingId: crate::UnityEngine::UIElements::BindingId,
        }
        methods {
            inst fn ShouldIgnoreChange(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, b: __il::Gc<crate::UnityEngine::UIElements::Binding>, id: crate::UnityEngine::UIElements::BindingId) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataBindingManager+IgnoreUIChangesScope")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataBindingManager/IgnoreUIChangesScope", feature = "UnityEngine+UIElements+DataBindingManager+IgnoreUIChangesScope")]
    struct DataBindingManager_IgnoreUIChangesScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_ScopeData: crate::UnityEngine::UIElements::DataBindingManager_IgnoreUIChangesData,
            pub manager: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(manager: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager>, target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingId: crate::UnityEngine::UIElements::BindingId, binding: __il::Gc<crate::UnityEngine::UIElements::Binding>) = ".ctor";
        }
    }
}
