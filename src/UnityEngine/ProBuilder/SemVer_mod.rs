use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+SemVer")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "SemVer", feature = "UnityEngine+ProBuilder+SemVer")]
    class SemVer: __il::Il2CppObject {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<__il::Gc<crate::UnityEngine::ProBuilder::SemVer>>,
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::ProBuilder::SemVer>>,
        }
        fields {
            pub m_Major: i32,
            pub m_Minor: i32,
            pub m_Patch: i32,
            pub m_Build: i32,
            pub m_Type: __il::Gc<__il::Il2CppString>,
            pub m_Metadata: __il::Gc<__il::Il2CppString>,
            pub m_Date: __il::Gc<__il::Il2CppString>,
        }
        consts {
            DefaultStringFormat: &'static str = "M.m.p-t.b";
        }
        methods {
            inst fn CompareTo_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_SemVer1(version: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>) -> i32 = "CompareTo";
            virtual(0) fn Equals_Il2CppObject0(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SemVer1(version: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>) -> bool = "Equals";
            static fn GetBuildNumber(input: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsValid() -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString_Il2CppString1(formatted: __il::Gc<__il::Il2CppString>, date: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_i32_i32_i32_Il2CppString_Il2CppString_Il2CppString2(major: i32, minor: i32, patch: i32, build: i32, _cordl_type: __il::Gc<__il::Il2CppString>, date: __il::Gc<__il::Il2CppString>, metadata: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString_1() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString0(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn TryGetVersionInfo(input: __il::Gc<__il::Il2CppString>, version: __il::ByRefMut<__il::Gc<crate::UnityEngine::ProBuilder::SemVer>>) -> bool;
            static fn WrapNoValue(value: i32) -> i32;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString1(formatted: __il::Gc<__il::Il2CppString>, date: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_Il2CppString_Il2CppString_Il2CppString2(major: i32, minor: i32, patch: i32, build: i32, _cordl_type: __il::Gc<__il::Il2CppString>, date: __il::Gc<__il::Il2CppString>, metadata: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_MajorMinorPatch() -> __il::Gc<crate::UnityEngine::ProBuilder::SemVer>;
            inst fn get_build() -> i32;
            inst fn get_date() -> __il::Gc<__il::Il2CppString>;
            inst fn get_major() -> i32;
            inst fn get_metadata() -> __il::Gc<__il::Il2CppString>;
            inst fn get_minor() -> i32;
            inst fn get_patch() -> i32;
            inst fn get_type() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>, right: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>) -> bool;
            static fn op_GreaterThan(left: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>, right: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>) -> bool;
            static fn op_GreaterThanOrEqual(left: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>, right: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>, right: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>) -> bool;
            static fn op_LessThan(left: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>, right: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>) -> bool;
            static fn op_LessThanOrEqual(left: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>, right: __il::Gc<crate::UnityEngine::ProBuilder::SemVer>) -> bool;
        }
    }
}
