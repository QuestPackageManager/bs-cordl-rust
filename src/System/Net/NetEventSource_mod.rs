use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetEventSource")]
cordl_type! {
    #[il2cpp("System.Net", "NetEventSource", feature = "System+Net+NetEventSource")]
    class NetEventSource: crate::System::Diagnostics::Tracing::EventSource {
        types {
            #[cfg(feature = "System+Net+NetEventSource+Keywords")]
            pub Keywords = crate::System::Net::NetEventSource_Keywords;
        }
        methods {
            static fn Associate_Il2CppObject_Il2CppObject0(first: __il::Gc<__il::Il2CppObject>, second: __il::Gc<__il::Il2CppObject>, memberName: __il::Gc<__il::Il2CppString>) = "Associate";
            inst fn Associate_Il2CppString_Il2CppString_Il2CppString1(thisOrContextObject: __il::Gc<__il::Il2CppString>, memberName: __il::Gc<__il::Il2CppString>, first: __il::Gc<__il::Il2CppString>, second: __il::Gc<__il::Il2CppString>) = "Associate";
            inst fn CriticalFailure(thisOrContextObject: __il::Gc<__il::Il2CppString>, memberName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>);
            static fn Enter_Il2CppObject_FormattableString_Il2CppString0(thisOrContextObject: __il::Gc<__il::Il2CppObject>, formattableString: __il::Gc<crate::System::FormattableString>, memberName: __il::Gc<__il::Il2CppString>) = "Enter";
            static fn Enter_Il2CppObject_Il2CppObject_Il2CppObject_Il2CppObject_Il2CppString2(thisOrContextObject: __il::Gc<__il::Il2CppObject>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>, memberName: __il::Gc<__il::Il2CppString>) = "Enter";
            static fn Enter_Il2CppObject_Il2CppObject_Il2CppString1(thisOrContextObject: __il::Gc<__il::Il2CppObject>, arg0: __il::Gc<__il::Il2CppObject>, memberName: __il::Gc<__il::Il2CppString>) = "Enter";
            inst fn Enter_Il2CppString_Il2CppString_Il2CppString3(thisOrContextObject: __il::Gc<__il::Il2CppString>, memberName: __il::Gc<__il::Il2CppString>, parameters: __il::Gc<__il::Il2CppString>) = "Enter";
            static fn Error(thisOrContextObject: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppObject>, memberName: __il::Gc<__il::Il2CppString>);
            inst fn ErrorMessage(thisOrContextObject: __il::Gc<__il::Il2CppString>, memberName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>);
            static fn Exit_Il2CppObject_FormattableString0(thisOrContextObject: __il::Gc<__il::Il2CppObject>, formattableString: __il::Gc<crate::System::FormattableString>, memberName: __il::Gc<__il::Il2CppString>) = "Exit";
            static fn Exit_Il2CppObject_Il2CppObject1(thisOrContextObject: __il::Gc<__il::Il2CppObject>, arg0: __il::Gc<__il::Il2CppObject>, memberName: __il::Gc<__il::Il2CppString>) = "Exit";
            inst fn Exit_Il2CppString_Il2CppString2(thisOrContextObject: __il::Gc<__il::Il2CppString>, memberName: __il::Gc<__il::Il2CppString>, result: __il::Gc<__il::Il2CppString>) = "Exit";
            static fn Fail(thisOrContextObject: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppObject>, memberName: __il::Gc<__il::Il2CppString>);
            static fn Format_FormattableString1(s: __il::Gc<crate::System::FormattableString>) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn Format_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "Format";
            static fn GetHashCode(value: __il::Gc<__il::Il2CppObject>) -> i32;
            static fn IdOf(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            static fn Info_Il2CppObject_FormattableString0(thisOrContextObject: __il::Gc<__il::Il2CppObject>, formattableString: __il::Gc<crate::System::FormattableString>, memberName: __il::Gc<__il::Il2CppString>) = "Info";
            static fn Info_Il2CppObject_Il2CppObject1(thisOrContextObject: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppObject>, memberName: __il::Gc<__il::Il2CppString>) = "Info";
            inst fn Info_Il2CppString_Il2CppString2(thisOrContextObject: __il::Gc<__il::Il2CppString>, memberName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>) = "Info";
            ctor fn New();
            inst fn WriteEvent(eventId: i32, arg1: __il::Gc<__il::Il2CppString>, arg2: __il::Gc<__il::Il2CppString>, arg3: __il::Gc<__il::Il2CppString>, arg4: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            static fn get_IsEnabled() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+NetEventSource+Keywords")]
cordl_type! {
    #[il2cpp("System.Net", "NetEventSource/Keywords", feature = "System+Net+NetEventSource+Keywords")]
    class NetEventSource_Keywords: __il::Il2CppObject {
        consts {
            Debug: i64 = 2i64;
            Default: i64 = 1i64;
            EnterExit: i64 = 4i64;
        }
    }
}
