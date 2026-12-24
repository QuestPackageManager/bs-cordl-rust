use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Logging+Debug")]
cordl_type! {
    #[il2cpp("BGNet.Logging", "Debug", feature = "BGNet+Logging+Debug")]
    class Debug: __il::Il2CppObject {
        types {
            #[cfg(feature = "BGNet+Logging+Debug+ILogger")]
            ILogger = crate::BGNet::Logging::Debug_ILogger;
            #[cfg(feature = "BGNet+Logging+Debug+LoggerLinkedList")]
            pub LoggerLinkedList = crate::BGNet::Logging::Debug_LoggerLinkedList;
        }
        methods {
            static fn AddLogger(logger: __il::Gc<crate::BGNet::Logging::Debug_ILogger>);
            static fn ClearAllLoggers();
            static fn Log(message: __il::Gc<__il::Il2CppString>);
            static fn LogError(message: __il::Gc<__il::Il2CppString>);
            static fn LogException(exception: __il::Gc<crate::System::Exception>, message: __il::Gc<__il::Il2CppString>);
            static fn LogWarning(message: __il::Gc<__il::Il2CppString>);
            static fn NoDomainReloadInit();
            static fn RemoveAndDisposeLogger(logger: __il::Gc<crate::BGNet::Logging::Debug_ILogger>);
            static fn _RemoveAndDisposeLogger_g__DisposeLogger_7_0(arg0: __il::ByRefMut<__il::ValueTypePadding<8>>) = "<RemoveAndDisposeLogger>g__DisposeLogger|7_0";
        }
    }
}
#[cfg(feature = "cordl_class_BGNet+Logging+Debug+ILogger")]
cordl_type! {
    #[il2cpp("BGNet.Logging", "Debug/ILogger", feature = "BGNet+Logging+Debug+ILogger")]
    interface Debug_ILogger, contract = Debug_ILogger_Methods {
        methods {
            virtual(1) fn LogError(message: __il::Gc<__il::Il2CppString>);
            virtual(2) fn LogException(exception: __il::Gc<crate::System::Exception>, message: __il::Gc<__il::Il2CppString>);
            virtual(0) fn LogInfo(message: __il::Gc<__il::Il2CppString>);
            virtual(3) fn LogWarning(message: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_BGNet+Logging+Debug+LoggerLinkedList")]
cordl_type! {
    #[il2cpp("BGNet.Logging", "Debug/LoggerLinkedList", feature = "BGNet+Logging+Debug+LoggerLinkedList")]
    class Debug_LoggerLinkedList: __il::Il2CppObject {
        fields {
            pub logger: __il::Gc<crate::BGNet::Logging::Debug_ILogger>,
            pub next: __il::Gc<crate::BGNet::Logging::Debug_LoggerLinkedList>,
        }
        methods {
            ctor fn New(logger: __il::Gc<crate::BGNet::Logging::Debug_ILogger>);
            inst fn _ctor(logger: __il::Gc<crate::BGNet::Logging::Debug_ILogger>) = ".ctor";
        }
    }
}
