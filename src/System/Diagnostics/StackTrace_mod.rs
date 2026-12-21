use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+StackTrace")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "StackTrace", feature = "System+Diagnostics+StackTrace")]
    class StackTrace: __il::Il2CppObject {
        fields {
            pub frames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Diagnostics::StackFrame>>>,
            pub captured_traces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Diagnostics::StackTrace>>>,
            pub debug_info: bool,
        }
        types {
            #[cfg(feature = "System+Diagnostics+StackTrace+TraceFormat")]
            pub TraceFormat = crate::System::Diagnostics::StackTrace_TraceFormat;
        }
        methods {
            inst fn AddFrames(sb: __il::Gc<crate::System::Text::StringBuilder>, separator: bool, isAsync: __il::ByRefMut<bool>) -> bool;
            static fn ConvertAsyncStateMachineMethod(method: __il::ByRefMut<__il::Gc<crate::System::Reflection::MethodBase>>, declaringType: __il::ByRefMut<__il::Gc<crate::System::Type>>);
            static fn GetAotId() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn GetFrame(index: i32) -> __il::Gc<crate::System::Diagnostics::StackFrame>;
            virtual(6) fn GetFrames() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Diagnostics::StackFrame>>>;
            inst fn GetFullNameForStackTrace(sb: __il::Gc<crate::System::Text::StringBuilder>, mi: __il::Gc<crate::System::Reflection::MethodBase>, needsNewLine: bool, skipped: __il::ByRefMut<bool>, isAsync: __il::ByRefMut<bool>);
            ctor fn New_0();
            ctor fn New_Exception__cordl_bool4(e: __il::Gc<crate::System::Exception>, fNeedFileInfo: bool);
            ctor fn New_Exception_i32__cordl_bool5(e: __il::Gc<crate::System::Exception>, skipFrames: i32, fNeedFileInfo: bool);
            ctor fn New__cordl_bool1(fNeedFileInfo: bool);
            ctor fn New_i32_2(skipFrames: i32);
            ctor fn New_i32__cordl_bool3(skipFrames: i32, fNeedFileInfo: bool);
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_StackTrace_TraceFormat1(traceFormat: crate::System::Diagnostics::StackTrace_TraceFormat) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Exception__cordl_bool4(e: __il::Gc<crate::System::Exception>, fNeedFileInfo: bool) = ".ctor";
            inst fn _ctor_Exception_i32__cordl_bool5(e: __il::Gc<crate::System::Exception>, skipFrames: i32, fNeedFileInfo: bool) = ".ctor";
            inst fn _ctor__cordl_bool1(fNeedFileInfo: bool) = ".ctor";
            inst fn _ctor_i32_2(skipFrames: i32) = ".ctor";
            inst fn _ctor_i32__cordl_bool3(skipFrames: i32, fNeedFileInfo: bool) = ".ctor";
            virtual(4) fn get_FrameCount() -> i32;
            static fn get_trace(e: __il::Gc<crate::System::Exception>, skipFrames: i32, fNeedFileInfo: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Diagnostics::StackFrame>>>;
            inst fn init_frames(skipFrames: i32, fNeedFileInfo: bool);
        }
    }
}
#[cfg(feature = "cordl_class_System+Diagnostics+StackTrace+TraceFormat")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "StackTrace/TraceFormat")]
    enum StackTrace_TraceFormat: i32 {
        NoResourceLookup = 2i32,
        Normal = 0i32,
        TrailingNewLine = 1i32,
    }
}
