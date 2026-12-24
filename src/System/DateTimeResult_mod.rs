use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DateTimeResult")]
cordl_type! {
    #[il2cpp("System", "DateTimeResult", feature = "System+DateTimeResult")]
    struct DateTimeResult {
        fields {
            pub Year: i32,
            pub Month: i32,
            pub Day: i32,
            pub Hour: i32,
            pub Minute: i32,
            pub Second: i32,
            pub fraction: f64,
            pub era: i32,
            pub flags: crate::System::ParseFlags,
            pub timeZoneOffset: crate::System::TimeSpan,
            pub calendar: __il::Gc<crate::System::Globalization::Calendar>,
            pub parsedDate: crate::System::DateTime,
            pub failure: crate::System::ParseFailureKind,
            pub failureMessageID: __il::Gc<__il::Il2CppString>,
            pub failureMessageFormatArgument: __il::Gc<__il::Il2CppObject>,
            pub failureArgumentName: __il::Gc<__il::Il2CppString>,
            pub originalDateTimeString: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub failedFormatSpecifier: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
        }
        methods {
            inst fn Init(originalDateTimeString: crate::System::ReadOnlySpan_1<__il::Il2CppChar>);
            inst fn SetBadDateTimeFailure();
            inst fn SetBadFormatSpecifierFailure_0() = "SetBadFormatSpecifierFailure";
            inst fn SetBadFormatSpecifierFailure_ReadOnlySpan_1_1(failedFormatSpecifier: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) = "SetBadFormatSpecifierFailure";
            inst fn SetDate(year: i32, month: i32, day: i32);
            inst fn SetFailure_Il2CppObject1(failure: crate::System::ParseFailureKind, failureMessageID: __il::Gc<__il::Il2CppString>, failureMessageFormatArgument: __il::Gc<__il::Il2CppObject>) = "SetFailure";
            inst fn SetFailure_Il2CppObject_Il2CppString2(failure: crate::System::ParseFailureKind, failureMessageID: __il::Gc<__il::Il2CppString>, failureMessageFormatArgument: __il::Gc<__il::Il2CppObject>, failureArgumentName: __il::Gc<__il::Il2CppString>) = "SetFailure";
            inst fn SetFailure_ParseFailureKind_Il2CppString0(failure: crate::System::ParseFailureKind, failureMessageID: __il::Gc<__il::Il2CppString>) = "SetFailure";
        }
    }
}
