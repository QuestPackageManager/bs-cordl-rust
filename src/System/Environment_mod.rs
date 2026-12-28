use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Environment")]
cordl_type! {
    #[il2cpp("System", "Environment", feature = "System+Environment")]
    class Environment: __il::Il2CppObject {
        consts {
            mono_corlib_version: &'static str = "1A5E0066-58DC-428A-B21C-0AD6CDAE2789";
        }
        types {
            #[cfg(feature = "System+Environment+SpecialFolder")]
            pub SpecialFolder = crate::System::Environment_SpecialFolder;
            #[cfg(feature = "System+Environment+SpecialFolderOption")]
            pub SpecialFolderOption = crate::System::Environment_SpecialFolderOption;
        }
        methods {
            static fn CreateVersionFromString(info: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Version>;
            static fn Exit(exitCode: i32);
            static fn FailFast_Exception1(message: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>) = "FailFast";
            static fn FailFast_Exception_Il2CppString2(message: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>, errorSource: __il::Gc<__il::Il2CppString>) = "FailFast";
            static fn FailFast_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "FailFast";
            static fn GetCommandLineArgs() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetEnvironmentVariable(variable: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetEnvironmentVariableNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetEnvironmentVariables() -> __il::Gc<crate::System::Collections::IDictionary>;
            static fn GetFolderPath_Environment_SpecialFolder0(folder: crate::System::Environment_SpecialFolder) -> __il::Gc<__il::Il2CppString> = "GetFolderPath";
            static fn GetFolderPath_Environment_SpecialFolderOption1(folder: crate::System::Environment_SpecialFolder, option: crate::System::Environment_SpecialFolderOption) -> __il::Gc<__il::Il2CppString> = "GetFolderPath";
            static fn GetIs64BitOperatingSystem() -> bool;
            static fn GetLogicalDrivesInternal() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetMachineConfigPath() -> __il::Gc<__il::Il2CppString>;
            static fn GetNewLine() -> __il::Gc<__il::Il2CppString>;
            static fn GetOSVersionString() -> __il::Gc<__il::Il2CppString>;
            static fn GetPageSize() -> i32;
            static fn GetResourceStringEncodingName(codePage: i32) -> __il::Gc<__il::Il2CppString>;
            static fn GetResourceString_Il2CppArray1(key: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "GetResourceString";
            static fn GetResourceString_Il2CppString0(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetResourceString";
            static fn GetStackTrace(e: __il::Gc<crate::System::Exception>, needFileInfo: bool) -> __il::Gc<__il::Il2CppString>;
            static fn GetWindowsFolderPath(folder: i32) -> __il::Gc<__il::Il2CppString>;
            static fn InternalSetEnvironmentVariable_Il2CppObject_i32_Il2CppObject_i32_0(variable: __il::Gc<__il::Il2CppObject>, variable_length: i32, value: __il::Gc<__il::Il2CppObject>, value_length: i32) = "InternalSetEnvironmentVariable";
            static fn InternalSetEnvironmentVariable_Il2CppString_Il2CppString1(variable: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "InternalSetEnvironmentVariable";
            static fn ReadXdgUserDir(config_dir: __il::Gc<__il::Il2CppString>, home_dir: __il::Gc<__il::Il2CppString>, key: __il::Gc<__il::Il2CppString>, fallback: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn SetEnvironmentVariable(variable: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            static fn UnixGetFolderPath(folder: crate::System::Environment_SpecialFolder, option: crate::System::Environment_SpecialFolderOption) -> __il::Gc<__il::Il2CppString>;
            static fn get_CurrentDirectory() -> __il::Gc<__il::Il2CppString>;
            static fn get_CurrentManagedThreadId() -> i32;
            static fn get_HasShutdownStarted() -> bool;
            static fn get_Is64BitOperatingSystem() -> bool;
            static fn get_Is64BitProcess() -> bool;
            static fn get_IsRunningOnWindows() -> bool;
            static fn get_IsUnix() -> bool;
            static fn get_MachineName() -> __il::Gc<__il::Il2CppString>;
            static fn get_NewLine() -> __il::Gc<__il::Il2CppString>;
            static fn get_OSVersion() -> __il::Gc<crate::System::OperatingSystem>;
            static fn get_Platform() -> crate::System::PlatformID;
            static fn get_ProcessorCount() -> i32;
            static fn get_StackTrace() -> __il::Gc<__il::Il2CppString>;
            static fn get_TickCount() -> i32;
            static fn get_UserDomainName() -> __il::Gc<__il::Il2CppString>;
            static fn get_UserName() -> __il::Gc<__il::Il2CppString>;
            static fn internalGetEnvironmentVariable(variable: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn internalGetEnvironmentVariable_native(variable: crate::System::IntPtr) -> __il::Gc<__il::Il2CppString>;
            static fn internalGetHome() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Environment+SpecialFolder")]
cordl_type! {
    #[il2cpp("System", "Environment/SpecialFolder")]
    enum Environment_SpecialFolder: i32 {
        Desktop = 0i32,
        Programs = 2i32,
        MyDocuments = 5i32,
        Favorites = 6i32,
        Startup = 7i32,
        Recent = 8i32,
        SendTo = 9i32,
        StartMenu = 11i32,
        MyMusic = 13i32,
        MyVideos = 14i32,
        DesktopDirectory = 16i32,
        MyComputer = 17i32,
        NetworkShortcuts = 19i32,
        Fonts = 20i32,
        Templates = 21i32,
        CommonStartMenu = 22i32,
        CommonPrograms = 23i32,
        CommonStartup = 24i32,
        CommonDesktopDirectory = 25i32,
        ApplicationData = 26i32,
        PrinterShortcuts = 27i32,
        LocalApplicationData = 28i32,
        InternetCache = 32i32,
        Cookies = 33i32,
        History = 34i32,
        CommonApplicationData = 35i32,
        Windows = 36i32,
        System = 37i32,
        ProgramFiles = 38i32,
        MyPictures = 39i32,
        UserProfile = 40i32,
        SystemX86 = 41i32,
        ProgramFilesX86 = 42i32,
        CommonProgramFiles = 43i32,
        CommonProgramFilesX86 = 44i32,
        CommonTemplates = 45i32,
        CommonDocuments = 46i32,
        CommonAdminTools = 47i32,
        AdminTools = 48i32,
        CommonMusic = 53i32,
        CommonPictures = 54i32,
        CommonVideos = 55i32,
        Resources = 56i32,
        LocalizedResources = 57i32,
        CommonOemLinks = 58i32,
        CDBurning = 59i32,
        ;
        Personal = MyDocuments,
    }
}
#[cfg(feature = "cordl_class_System+Environment+SpecialFolderOption")]
cordl_type! {
    #[il2cpp("System", "Environment/SpecialFolderOption")]
    enum Environment_SpecialFolderOption: i32 {
        None = 0i32,
        DoNotVerify = 16384i32,
        Create = 32768i32,
    }
}
