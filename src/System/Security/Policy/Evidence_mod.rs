use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Policy+Evidence")]
cordl_type! {
    #[il2cpp("System.Security.Policy", "Evidence", feature = "System+Security+Policy+Evidence")]
    class Evidence: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _locked: bool,
            pub hostEvidenceList: __il::Gc<crate::System::Collections::ArrayList>,
            pub assemblyEvidenceList: __il::Gc<crate::System::Collections::ArrayList>,
        }
        types {
            #[cfg(feature = "System+Security+Policy+Evidence+EvidenceEnumerator")]
            pub EvidenceEnumerator = crate::System::Security::Policy::Evidence_EvidenceEnumerator;
        }
        methods {
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Security+Policy+Evidence+EvidenceEnumerator")]
cordl_type! {
    #[il2cpp("System.Security.Policy", "Evidence/EvidenceEnumerator", feature = "System+Security+Policy+Evidence+EvidenceEnumerator")]
    class Evidence_EvidenceEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub currentEnum: __il::Gc<crate::System::Collections::IEnumerator>,
            pub hostEnum: __il::Gc<crate::System::Collections::IEnumerator>,
            pub assemblyEnum: __il::Gc<crate::System::Collections::IEnumerator>,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(hostenum: __il::Gc<crate::System::Collections::IEnumerator>, assemblyenum: __il::Gc<crate::System::Collections::IEnumerator>);
            inst fn Reset();
            inst fn _ctor(hostenum: __il::Gc<crate::System::Collections::IEnumerator>, assemblyenum: __il::Gc<crate::System::Collections::IEnumerator>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
