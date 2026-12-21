use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+TraceSource")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "TraceSource", feature = "System+Diagnostics+TraceSource")]
    class TraceSource: __il::Il2CppObject {
        fields {
            pub internalSwitch: __il::Gc<crate::System::Diagnostics::SourceSwitch>,
            pub listeners: __il::Gc<crate::System::Diagnostics::TraceListenerCollection>,
            pub attributes: __il::Gc<crate::System::Collections::Specialized::StringDictionary>,
            pub switchLevel: crate::System::Diagnostics::SourceLevels,
            pub sourceName: __il::Gc<__il::Il2CppString>,
            pub _initCalled: bool,
        }
        methods {
            inst fn Flush();
            inst fn Initialize();
            ctor fn New_Il2CppString0(name: __il::Gc<__il::Il2CppString>);
            ctor fn New_SourceLevels1(name: __il::Gc<__il::Il2CppString>, defaultLevel: crate::System::Diagnostics::SourceLevels);
            inst fn NoConfigInit();
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SourceLevels1(name: __il::Gc<__il::Il2CppString>, defaultLevel: crate::System::Diagnostics::SourceLevels) = ".ctor";
            static fn _pruneCachedTraceSources();
            inst fn get_Listeners() -> __il::Gc<crate::System::Diagnostics::TraceListenerCollection>;
            inst fn get_Switch() -> __il::Gc<crate::System::Diagnostics::SourceSwitch>;
        }
    }
}
