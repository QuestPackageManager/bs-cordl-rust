use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Console")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "Console", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Console")]
    class Console: crate::Meta::XR::ImmersiveDebugger::UserInterface::DebugPanel, marker = UnityObject {
        fields {
            pub _Dirty_k__BackingField: bool,
            pub _scrollView: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollView>,
            pub _scrollViewLogDetails: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollView>,
            pub _proxyFlex: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ProxyFlex_2<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::ConsoleLine>, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::ProxyConsoleLine>>>,
            pub _flex: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
            pub _buttonsAnchor: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
            pub _severities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::SeverityEntry>>>,
            pub _severitiesPerType: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::LogType, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::SeverityEntry>>>,
            pub _entries: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>>>,
            pub _allEntries: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>>>,
            pub _entryMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>>>,
            pub _logDetailLabel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>,
            pub _collapseBtn: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>,
            pub _collapseActiveIcon: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _collapseInactiveIcon: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _logDetailPaneCloseBtn: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ButtonWithIcon>,
            pub _currentPosition: crate::UnityEngine::Vector3,
            pub _targetPosition: crate::UnityEngine::Vector3,
            pub _lerpSpeed: f32,
            pub _lerpCompleted: bool,
            pub _logDetailPaneBackground: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _logDetailPaneBackgroundImageStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
            pub _LogCollapseMode_k__BackingField: bool,
            pub _MaximumNumberOfLogEntries_k__BackingField: i32,
        }
        consts {
            ContractedLogPanelBottomMargin: i32 = 140i32;
            FullLogPanelBottomMargin: i32 = 40i32;
            NumberOfLines: i32 = 14i32;
        }
        methods {
            inst fn AppendToProxyFlex(entry: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>);
            inst fn Clear();
            static fn ComputeLogHash(content: __il::Gc<__il::Il2CppString>, stackTrace: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn EnqueueLogEntry(logString: __il::Gc<__il::Il2CppString>, stackTrace: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::LogType);
            inst fn FlattenEntries();
            inst fn GetSeverity(logType: crate::UnityEngine::LogType) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::SeverityEntry>;
            inst fn HideLogDetailsPanel();
            inst fn MergeEntries();
            ctor fn New();
            inst fn OnConsoleLineClicked(entry: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>);
            virtual(10) fn OnDisable();
            virtual(11) fn OnEnable();
            virtual(4) fn OnTransparencyChanged();
            inst fn RefreshAllEntries();
            inst fn RegisterControl(buttonName: __il::Gc<__il::Il2CppString>, icon: __il::Gc<crate::UnityEngine::Texture2D>, style: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>, callback: __il::Gc<crate::System::Action>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>;
            inst fn RegisterCount() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>;
            inst fn RemoveLogEntry(logEntry: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>);
            inst fn ResetLogCount();
            inst fn SetPanelPosition(distanceOption: crate::Meta::XR::ImmersiveDebugger::RuntimeSettings_DistanceOption, skipAnimation: bool);
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn ShowLogDetailsPanel();
            inst fn ToggleCollapseMode();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_Dirty() -> bool;
            inst fn get_LogCollapseMode() -> bool;
            inst fn get_MaximumNumberOfLogEntries() -> i32;
            inst fn set_Dirty(value: bool);
            inst fn set_LogCollapseMode(value: bool);
            inst fn set_LogDetailBackgroundStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            inst fn set_MaximumNumberOfLogEntries(value: i32);
        }
    }
}
