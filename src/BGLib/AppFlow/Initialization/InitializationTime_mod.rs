use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+InitializationTime")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "InitializationTime", feature = "BGLib+AppFlow+Initialization+InitializationTime")]
    class InitializationTime: __il::Il2CppObject {
        fields {
            pub asyncLoadersDuration: crate::System::TimeSpan,
            pub asyncInstallersDuration: crate::System::TimeSpan,
            pub _exitEditorTimestamp: i64,
            pub _startApplicationTimestamp: i64,
            pub _startGameInitializationTimestamp: i64,
            pub _endPreloadTimestamp: i64,
            pub _endSceneContextTimestamp: i64,
            pub _endInitializationTimeStamp: i64,
        }
        methods {
            static fn GetElapsedTime(startingTimestamp: i64, endingTimestamp: i64) -> crate::System::TimeSpan;
            static fn InitializeWithEditorTimestamp();
            static fn LogEventName(eventName: __il::Gc<__il::Il2CppString>);
            static fn LogVerbose(log: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn ReportGameInitializationStarted();
            inst fn ReportInitializationEnded();
            inst fn ReportPreloadEnded();
            inst fn ReportSceneContextEnded();
            static fn RunBeforeInitialization();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            static fn get_Current() -> __il::Gc<crate::BGLib::AppFlow::Initialization::InitializationTime>;
            static fn set_Current(value: __il::Gc<crate::BGLib::AppFlow::Initialization::InitializationTime>);
        }
    }
}
