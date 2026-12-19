using System;
using System.Runtime.InteropServices;

namespace UnityFileDialog.Interop
{
    internal static class NativeFunctions
    {
        private const string Lib = "ufb";

        // ---- COMMON ----
        [DllImport(Lib)] public static unsafe extern bool ufb_take_last_error(RawString* outStr);
        [DllImport(Lib)] public static unsafe extern void ufb_raw_string_free(void* handle);
        [DllImport(Lib)] public static unsafe extern void ufb_raw_string_array_free(void* handle);
        [DllImport(Lib)] public static extern sbyte ufb_reveal_path(RawStringIn str);

        // ----- SAVE -----
        [DllImport(Lib)] public static unsafe extern sbyte ufb_platform_save(void* options, RawString* outStr);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_save_options_create(void** out_handle);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_save_options_set_can_create_directories(void* handle, bool enable);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_save_options_set_initial_directory(void* handle, RawStringIn str);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_save_options_set_title(void* handle, RawStringIn str);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_save_options_set_filename(void* handle, RawStringIn str);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_save_options_set_filters(void* handle, RawFilterIn[] filters, uint filterCount);

        [DllImport(Lib)] public static unsafe extern void ufb_save_options_free(void* handle);

        // ----- SAVE -----
        [DllImport(Lib)] public static unsafe extern sbyte ufb_platform_open(void* options, RawString* outStr);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_platform_open_multi(void* options, RawStringArray* outStr);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_open_options_create(void** out_handle);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_open_options_set_directory_mode(void* handle, bool enable);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_open_options_set_can_create_directories(void* handle, bool enable);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_open_options_set_initial_directory(void* handle, RawStringIn str);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_open_options_set_title(void* handle, RawStringIn str);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_open_options_set_filename(void* handle, RawStringIn str);
        [DllImport(Lib)] public static unsafe extern sbyte ufb_open_options_set_filters(void* handle, RawFilterIn[] filters, uint filterCount);
        [DllImport(Lib)] public static unsafe extern void ufb_open_options_free(void* handle);

        public static unsafe Exception TakeLastError()
        {
            RawString outStr;
            if (!ufb_take_last_error(&outStr)) return new ApplicationException("error info not provided");
            var value = outStr.GetValue();
            outStr.Free();
            return new ApplicationException(value);
        }

        public static bool HandleResult(sbyte value)
        {
            switch (value)
            {
                case 0:
                    return false;
                case 1:
                    return true;
                case -1:
                    throw TakeLastError();
                default:
                    throw new ApplicationException("unknown native result");
            }
        }
    }
}