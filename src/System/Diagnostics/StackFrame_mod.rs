use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+StackFrame")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "StackFrame", feature = "System+Diagnostics+StackFrame")]
    class StackFrame: __il::Il2CppObject {
        fields {
            pub ilOffset: i32,
            pub nativeOffset: i32,
            pub methodAddress: i64,
            pub methodIndex: u32,
            pub methodBase: __il::Gc<crate::System::Reflection::MethodBase>,
            pub fileName: __il::Gc<__il::Il2CppString>,
            pub lineNumber: i32,
            pub columnNumber: i32,
            pub internalMethodName: __il::Gc<__il::Il2CppString>,
        }
        consts {
            OFFSET_UNKNOWN: i32 = -1i32;
        }
        methods {
            virtual(4) fn GetFileLineNumber() -> i32;
            virtual(5) fn GetFileName() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn GetILOffset() -> i32;
            inst fn GetInternalMethodName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn GetMethod() -> __il::Gc<crate::System::Reflection::MethodBase>;
            inst fn GetMethodAddress() -> i64;
            inst fn GetMethodIndex() -> u32;
            virtual(8) fn GetNativeOffset() -> i32;
            inst fn GetSecureFileName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New_i32__cordl_bool1(skipFrames: i32, fNeedFileInfo: bool);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32__cordl_bool1(skipFrames: i32, fNeedFileInfo: bool) = ".ctor";
            static fn get_frame_info(skip: i32, needFileInfo: bool, method: __il::ByRefMut<__il::Gc<crate::System::Reflection::MethodBase>>, iloffset: __il::ByRefMut<i32>, native_offset: __il::ByRefMut<i32>, file: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, line: __il::ByRefMut<i32>, column: __il::ByRefMut<i32>) -> bool;
        }
    }
}
