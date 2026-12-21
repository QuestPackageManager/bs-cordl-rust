use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+PropertyPath")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyPath", feature = "Unity+Properties+PropertyPath")]
    struct PropertyPath {
        implements {
            crate::System::IEquatable_1<crate::Unity::Properties::PropertyPath>,
        }
        fields {
            pub m_Part0: crate::Unity::Properties::PropertyPathPart,
            pub m_Part1: crate::Unity::Properties::PropertyPathPart,
            pub m_Part2: crate::Unity::Properties::PropertyPathPart,
            pub m_Part3: crate::Unity::Properties::PropertyPathPart,
            pub m_AdditionalParts: __il::Gc<__il::Il2CppArray<crate::Unity::Properties::PropertyPathPart>>,
            pub _Length_k__BackingField: i32,
        }
        consts {
            k_InlineCount: i32 = 4i32;
        }
        methods {
            static fn AppendIndex(path: __il::ByRef<crate::Unity::Properties::PropertyPath>, index: i32) -> crate::Unity::Properties::PropertyPath;
            static fn AppendPart(path: __il::ByRef<crate::Unity::Properties::PropertyPath>, part: __il::ByRef<crate::Unity::Properties::PropertyPathPart>) -> crate::Unity::Properties::PropertyPath;
            static fn AppendProperty(path: __il::ByRef<crate::Unity::Properties::PropertyPath>, property: __il::Gc<crate::Unity::Properties::IProperty>) -> crate::Unity::Properties::PropertyPath;
            static fn AppendToBuilder(part: __il::ByRef<crate::Unity::Properties::PropertyPathPart>, builder: __il::Gc<crate::System::Text::StringBuilder>);
            static fn Combine(path: __il::ByRef<crate::Unity::Properties::PropertyPath>, pathToAppend: __il::ByRef<crate::Unity::Properties::PropertyPath>) -> crate::Unity::Properties::PropertyPath;
            static fn ConstructFromPath(path: __il::Gc<__il::Il2CppString>) -> crate::Unity::Properties::PropertyPath;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PropertyPath0(other: crate::Unity::Properties::PropertyPath) -> bool = "Equals";
            static fn FromIndex(index: i32) -> crate::Unity::Properties::PropertyPath;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetParts(path: __il::ByRef<crate::Unity::Properties::PropertyPath>, parts: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Properties::PropertyPathPart>>);
            static fn Pop(path: __il::ByRef<crate::Unity::Properties::PropertyPath>) -> crate::Unity::Properties::PropertyPath;
            static fn SubPath(path: __il::ByRef<crate::Unity::Properties::PropertyPath>, startIndex: i32, length: i32) -> crate::Unity::Properties::PropertyPath;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn _ConstructFromPath_g__ReadNext_36_1(arg0: __il::ByRefMut<__il::ValueTypePadding<24>>) = "<ConstructFromPath>g__ReadNext|36_1";
            static fn _ConstructFromPath_g__TrimStart_36_0(arg0: __il::ByRefMut<__il::ValueTypePadding<24>>) = "<ConstructFromPath>g__TrimStart|36_0";
            inst fn _ctor_ByRef1(part: __il::ByRef<crate::Unity::Properties::PropertyPathPart>) = ".ctor";
            inst fn _ctor_ByRef_ByRef2(part0: __il::ByRef<crate::Unity::Properties::PropertyPathPart>, part1: __il::ByRef<crate::Unity::Properties::PropertyPathPart>) = ".ctor";
            inst fn _ctor_ByRef_ByRef_ByRef3(part0: __il::ByRef<crate::Unity::Properties::PropertyPathPart>, part1: __il::ByRef<crate::Unity::Properties::PropertyPathPart>, part2: __il::ByRef<crate::Unity::Properties::PropertyPathPart>) = ".ctor";
            inst fn _ctor_ByRef_ByRef_ByRef_ByRef4(part0: __il::ByRef<crate::Unity::Properties::PropertyPathPart>, part1: __il::ByRef<crate::Unity::Properties::PropertyPathPart>, part2: __il::ByRef<crate::Unity::Properties::PropertyPathPart>, part3: __il::ByRef<crate::Unity::Properties::PropertyPathPart>) = ".ctor";
            inst fn _ctor_Il2CppString0(path: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_List_1_5(parts: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Properties::PropertyPathPart>>) = ".ctor";
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> crate::Unity::Properties::PropertyPathPart;
            inst fn get_Length() -> i32;
            static fn op_Equality(lhs: crate::Unity::Properties::PropertyPath, rhs: crate::Unity::Properties::PropertyPath) -> bool;
            static fn op_Inequality(lhs: crate::Unity::Properties::PropertyPath, rhs: crate::Unity::Properties::PropertyPath) -> bool;
        }
    }
}
