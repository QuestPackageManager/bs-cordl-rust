use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+ProcessStartInfo")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "ProcessStartInfo", feature = "System+Diagnostics+ProcessStartInfo")]
    class ProcessStartInfo: __il::Il2CppObject {
        fields {
            pub fileName: __il::Gc<__il::Il2CppString>,
            pub arguments: __il::Gc<__il::Il2CppString>,
            pub directory: __il::Gc<__il::Il2CppString>,
            pub verb: __il::Gc<__il::Il2CppString>,
            pub windowStyle: crate::System::Diagnostics::ProcessWindowStyle,
            pub errorDialog: bool,
            pub errorDialogParentHandle: crate::System::IntPtr,
            pub useShellExecute: bool,
            pub userName: __il::Gc<__il::Il2CppString>,
            pub domain: __il::Gc<__il::Il2CppString>,
            pub password: __il::Gc<crate::System::Security::SecureString>,
            pub passwordInClearText: __il::Gc<__il::Il2CppString>,
            pub loadUserProfile: bool,
            pub redirectStandardInput: bool,
            pub redirectStandardOutput: bool,
            pub redirectStandardError: bool,
            pub standardOutputEncoding: __il::Gc<crate::System::Text::Encoding>,
            pub standardErrorEncoding: __il::Gc<crate::System::Text::Encoding>,
            pub createNoWindow: bool,
            pub weakParentProcess: __il::Gc<crate::System::WeakReference>,
            pub environmentVariables: __il::Gc<crate::System::Collections::Specialized::StringDictionary>,
            pub _argumentList: __il::Gc<crate::System::Collections::ObjectModel::Collection_1<__il::Gc<__il::Il2CppString>>>,
            pub environment: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub _StandardInputEncoding_k__BackingField: __il::Gc<crate::System::Text::Encoding>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Process1(parent: __il::Gc<crate::System::Diagnostics::Process>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Process1(parent: __il::Gc<crate::System::Diagnostics::Process>) = ".ctor";
            inst fn get_ArgumentList() -> __il::Gc<crate::System::Collections::ObjectModel::Collection_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_Arguments() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Domain() -> __il::Gc<__il::Il2CppString>;
            inst fn get_EnvironmentVariables() -> __il::Gc<crate::System::Collections::Specialized::StringDictionary>;
            inst fn get_FileName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_HaveEnvVars() -> bool;
            inst fn get_LoadUserProfile() -> bool;
            inst fn get_Password() -> __il::Gc<crate::System::Security::SecureString>;
            inst fn get_RedirectStandardError() -> bool;
            inst fn get_RedirectStandardInput() -> bool;
            inst fn get_RedirectStandardOutput() -> bool;
            inst fn get_StandardErrorEncoding() -> __il::Gc<crate::System::Text::Encoding>;
            inst fn get_StandardInputEncoding() -> __il::Gc<crate::System::Text::Encoding>;
            inst fn get_StandardOutputEncoding() -> __il::Gc<crate::System::Text::Encoding>;
            inst fn get_UseShellExecute() -> bool;
            inst fn get_UserName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_WorkingDirectory() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Arguments(value: __il::Gc<__il::Il2CppString>);
            inst fn set_CreateNoWindow(value: bool);
            inst fn set_FileName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_RedirectStandardError(value: bool);
            inst fn set_RedirectStandardInput(value: bool);
            inst fn set_RedirectStandardOutput(value: bool);
            inst fn set_UseShellExecute(value: bool);
            inst fn set_WindowStyle(value: crate::System::Diagnostics::ProcessWindowStyle);
        }
    }
}
