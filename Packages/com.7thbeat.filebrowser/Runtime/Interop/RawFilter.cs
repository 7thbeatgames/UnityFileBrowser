using System.Linq;
using System.Runtime.InteropServices;
using UnityEngine;

namespace UnityFileDialog.Interop
{
    [StructLayout(LayoutKind.Sequential)]
    internal struct RawFilterIn
    {
        public RawStringIn name;
        public RawStringIn extensions;

        public RawFilterIn(Filter filter)
        {
            name = new RawStringIn(filter.Name);
            extensions = new RawStringIn(string.Join('\x00', filter.Extensions));
        }
    }
}
