use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Version")]
cordl_type! {
    #[il2cpp("System", "Version", feature = "System+Version")]
    class Version: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
            crate::System::IComparable,
            crate::System::IComparable_1<__il::Gc<crate::System::Version>>,
            crate::System::IEquatable_1<__il::Gc<crate::System::Version>>,
            crate::System::ISpanFormattable,
        }
        fields {
            pub _Major: i32,
            pub _Minor: i32,
            pub _Build: i32,
            pub _Revision: i32,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn CompareTo_Il2CppObject0(version: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_Version1(value: __il::Gc<crate::System::Version>) -> i32 = "CompareTo";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Version1(obj: __il::Gc<crate::System::Version>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_4();
            ctor fn New_Il2CppString3(version: __il::Gc<__il::Il2CppString>);
            ctor fn New_Version5(version: __il::Gc<crate::System::Version>);
            ctor fn New_i32_i32_2(major: i32, minor: i32);
            ctor fn New_i32_i32_i32_1(major: i32, minor: i32, build: i32);
            ctor fn New_i32_i32_i32_i32_0(major: i32, minor: i32, build: i32, revision: i32);
            static fn Parse(input: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Version>;
            static fn ParseVersion(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, throwOnFailure: bool) -> __il::Gc<crate::System::Version>;
            inst fn System_ISpanFormattable_TryFormat(destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>) -> bool = "System.ISpanFormattable.TryFormat";
            inst fn ToCachedStringBuilder(fieldCount: i32) -> __il::Gc<crate::System::Text::StringBuilder>;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_i32_1(fieldCount: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn TryFormat_ByRefMut0(destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool = "TryFormat";
            inst fn TryFormat_i32_ByRefMut1(destination: crate::System::Span_1<__il::Il2CppChar>, fieldCount: i32, charsWritten: __il::ByRefMut<i32>) -> bool = "TryFormat";
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<__il::Gc<crate::System::Version>>) -> bool;
            static fn TryParseComponent(component: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, componentName: __il::Gc<__il::Il2CppString>, throwOnFailure: bool, parsedComponent: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor_4() = ".ctor";
            inst fn _ctor_Il2CppString3(version: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Version5(version: __il::Gc<crate::System::Version>) = ".ctor";
            inst fn _ctor_i32_i32_2(major: i32, minor: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_1(major: i32, minor: i32, build: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_0(major: i32, minor: i32, build: i32, revision: i32) = ".ctor";
            inst fn get_Build() -> i32;
            inst fn get_DefaultFormatFieldCount() -> i32;
            inst fn get_Major() -> i32;
            inst fn get_Minor() -> i32;
            inst fn get_Revision() -> i32;
            static fn op_Equality(v1: __il::Gc<crate::System::Version>, v2: __il::Gc<crate::System::Version>) -> bool;
            static fn op_GreaterThan(v1: __il::Gc<crate::System::Version>, v2: __il::Gc<crate::System::Version>) -> bool;
            static fn op_GreaterThanOrEqual(v1: __il::Gc<crate::System::Version>, v2: __il::Gc<crate::System::Version>) -> bool;
            static fn op_Inequality(v1: __il::Gc<crate::System::Version>, v2: __il::Gc<crate::System::Version>) -> bool;
            static fn op_LessThan(v1: __il::Gc<crate::System::Version>, v2: __il::Gc<crate::System::Version>) -> bool;
            static fn op_LessThanOrEqual(v1: __il::Gc<crate::System::Version>, v2: __il::Gc<crate::System::Version>) -> bool;
        }
    }
}
