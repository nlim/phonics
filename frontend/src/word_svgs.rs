/// Custom colorful SVG illustrations for additional 3-letter and 4-letter Word Practice words.
pub const EXTRA_WORDS: &[(&str, &str)] = &[
    // ==================== 25 NEW 3-LETTER WORDS ====================
    (
        "ant",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#e8f8e8"/>
  <ellipse cx="120" cy="182" rx="92" ry="26" fill="#74c69d"/>
  <path d="M35 182 Q120 165 205 182" stroke="#40916c" stroke-width="3" fill="none"/>
  <!-- legs -->
  <g stroke="#3d1e12" stroke-width="4" stroke-linecap="round" fill="none">
    <path d="M98 136 L82 162 L72 174"/>
    <path d="M116 140 L114 168 L108 178"/>
    <path d="M134 136 L148 164 L158 174"/>
    <path d="M95 128 L76 142 L66 154"/>
    <path d="M136 128 L156 142 L166 154"/>
  </g>
  <!-- abdomen, thorax, head -->
  <ellipse cx="152" cy="126" rx="28" ry="22" fill="#9d2a1c"/>
  <ellipse cx="114" cy="126" rx="18" ry="15" fill="#b53324"/>
  <circle cx="80" cy="116" r="20" fill="#c93b2b"/>
  <!-- antennae -->
  <path d="M72 98 Q62 72 48 76" stroke="#3d1e12" stroke-width="3.5" fill="none" stroke-linecap="round"/>
  <path d="M84 96 Q88 70 100 72" stroke="#3d1e12" stroke-width="3.5" fill="none" stroke-linecap="round"/>
  <circle cx="48" cy="76" r="3.5" fill="#3d1e12"/>
  <circle cx="100" cy="72" r="3.5" fill="#3d1e12"/>
  <!-- eyes & smile -->
  <circle cx="72" cy="112" r="5" fill="#fff"/>
  <circle cx="71" cy="112" r="2.5" fill="#1d1d1d"/>
  <circle cx="84" cy="112" r="5" fill="#fff"/>
  <circle cx="83" cy="112" r="2.5" fill="#1d1d1d"/>
  <path d="M70 124 Q78 131 86 124" stroke="#3d1e12" stroke-width="2.5" fill="none" stroke-linecap="round"/>
</svg>"##,
    ),
    (
        "bat",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#1d244d"/>
  <circle cx="188" cy="52" r="24" fill="#fde68a"/>
  <circle cx="198" cy="46" r="20" fill="#1d244d"/>
  <circle cx="45" cy="48" r="3" fill="#fff"/>
  <circle cx="75" cy="36" r="2.5" fill="#fff"/>
  <circle cx="145" cy="42" r="3" fill="#fff"/>
  <!-- wings -->
  <path d="M120 124 Q70 72 22 108 Q42 130 56 154 Q76 134 94 150 Q108 136 120 144 Z" fill="#4c3575"/>
  <path d="M120 124 Q170 72 218 108 Q198 130 184 154 Q164 134 146 150 Q132 136 120 144 Z" fill="#4c3575"/>
  <!-- body & head -->
  <ellipse cx="120" cy="136" rx="26" ry="30" fill="#5b3e8c"/>
  <circle cx="120" cy="104" r="22" fill="#6b4c9a"/>
  <!-- ears -->
  <polygon points="102,90 96,64 114,84" fill="#6b4c9a"/>
  <polygon points="138,90 144,64 126,84" fill="#6b4c9a"/>
  <polygon points="103,86 100,72 110,83" fill="#f4a2b8"/>
  <polygon points="137,86 140,72 130,83" fill="#f4a2b8"/>
  <!-- eyes & fangs -->
  <circle cx="111" cy="102" r="5.5" fill="#fde047"/>
  <circle cx="129" cy="102" r="5.5" fill="#fde047"/>
  <circle cx="111" cy="102" r="2.5" fill="#1d1d1d"/>
  <circle cx="129" cy="102" r="2.5" fill="#1d1d1d"/>
  <path d="M112 114 Q120 120 128 114" stroke="#1d1d1d" stroke-width="2.5" fill="none" stroke-linecap="round"/>
  <polygon points="114,115 117,121 119,116" fill="#fff"/>
  <polygon points="126,115 123,121 121,116" fill="#fff"/>
</svg>"##,
    ),
    (
        "bee",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#e0f4ff"/>
  <!-- wings -->
  <ellipse cx="106" cy="88" rx="22" ry="34" transform="rotate(-24 106 88)" fill="#fff" fill-opacity="0.88" stroke="#90caf9" stroke-width="3"/>
  <ellipse cx="144" cy="88" rx="22" ry="34" transform="rotate(24 144 88)" fill="#fff" fill-opacity="0.88" stroke="#90caf9" stroke-width="3"/>
  <!-- stinger -->
  <polygon points="178,136 198,140 178,146" fill="#2b2d42"/>
  <!-- body -->
  <ellipse cx="124" cy="138" rx="56" ry="38" fill="#ffd166" stroke="#2b2d42" stroke-width="4"/>
  <!-- stripes -->
  <path d="M112 102 Q118 138 112 174" stroke="#2b2d42" stroke-width="14" fill="none"/>
  <path d="M142 104 Q148 138 142 172" stroke="#2b2d42" stroke-width="14" fill="none"/>
  <!-- face -->
  <circle cx="84" cy="130" r="6" fill="#2b2d42"/>
  <circle cx="82" cy="128" r="2" fill="#fff"/>
  <circle cx="82" cy="144" r="5" fill="#ff9eb5" fill-opacity="0.7"/>
  <path d="M78 146 Q88 155 96 146" stroke="#2b2d42" stroke-width="3" fill="none" stroke-linecap="round"/>
  <!-- antennae -->
  <path d="M78 108 Q64 84 52 90" stroke="#2b2d42" stroke-width="3.5" fill="none" stroke-linecap="round"/>
  <path d="M90 104 Q82 80 72 82" stroke="#2b2d42" stroke-width="3.5" fill="none" stroke-linecap="round"/>
  <circle cx="52" cy="90" r="4" fill="#2b2d42"/>
  <circle cx="72" cy="82" r="4" fill="#2b2d42"/>
</svg>"##,
    ),
    (
        "box",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fef3e2"/>
  <!-- back inside -->
  <polygon points="62,92 120,68 178,92 120,116" fill="#9c6644"/>
  <!-- left flap -->
  <polygon points="62,92 34,74 88,52 120,68" fill="#ddb892" stroke="#7f5539" stroke-width="3"/>
  <!-- right flap -->
  <polygon points="178,92 206,74 152,52 120,68" fill="#e6ccb2" stroke="#7f5539" stroke-width="3"/>
  <!-- front left face -->
  <polygon points="62,92 120,116 120,192 62,166" fill="#c89362" stroke="#7f5539" stroke-width="3"/>
  <!-- front right face -->
  <polygon points="178,92 120,116 120,192 178,166" fill="#b07d50" stroke="#7f5539" stroke-width="3"/>
  <!-- front flaps -->
  <polygon points="62,92 120,116 96,136 40,110" fill="#e6ccb2" stroke="#7f5539" stroke-width="3"/>
  <polygon points="178,92 120,116 144,136 200,110" fill="#ddb892" stroke="#7f5539" stroke-width="3"/>
</svg>"##,
    ),
    (
        "bug",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#e8f9e9"/>
  <!-- legs -->
  <g stroke="#222" stroke-width="5" stroke-linecap="round">
    <line x1="74" y1="112" x2="46" y2="98"/>
    <line x1="68" y1="138" x2="40" y2="140"/>
    <line x1="76" y1="162" x2="50" y2="180"/>
    <line x1="166" y1="112" x2="194" y2="98"/>
    <line x1="172" y1="138" x2="200" y2="140"/>
    <line x1="164" y1="162" x2="190" y2="180"/>
  </g>
  <!-- head -->
  <circle cx="120" cy="78" r="28" fill="#222"/>
  <path d="M106 54 Q96 34 84 38" stroke="#222" stroke-width="4" fill="none" stroke-linecap="round"/>
  <path d="M134 54 Q144 34 156 38" stroke="#222" stroke-width="4" fill="none" stroke-linecap="round"/>
  <circle cx="110" cy="74" r="5" fill="#fff"/>
  <circle cx="130" cy="74" r="5" fill="#fff"/>
  <circle cx="110" cy="74" r="2.2" fill="#222"/>
  <circle cx="130" cy="74" r="2.2" fill="#222"/>
  <!-- red ladybug shell -->
  <ellipse cx="120" cy="142" rx="52" ry="56" fill="#e63946" stroke="#222" stroke-width="4"/>
  <line x1="120" y1="88" x2="120" y2="198" stroke="#222" stroke-width="4"/>
  <circle cx="94" cy="124" r="10" fill="#222"/>
  <circle cx="146" cy="124" r="10" fill="#222"/>
  <circle cx="98" cy="162" r="9" fill="#222"/>
  <circle cx="142" cy="162" r="9" fill="#222"/>
</svg>"##,
    ),
    (
        "bus",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#dbeafe"/>
  <rect x="0" y="176" width="240" height="64" fill="#64748b"/>
  <!-- bus body -->
  <rect x="26" y="76" width="188" height="94" rx="16" fill="#facc15" stroke="#b45309" stroke-width="4"/>
  <!-- stripe -->
  <rect x="28" y="138" width="184" height="10" fill="#1e293b"/>
  <!-- windows -->
  <rect x="38" y="90" width="32" height="36" rx="5" fill="#bae6fd" stroke="#b45309" stroke-width="2.5"/>
  <rect x="78" y="90" width="32" height="36" rx="5" fill="#bae6fd" stroke="#b45309" stroke-width="2.5"/>
  <rect x="118" y="90" width="32" height="36" rx="5" fill="#bae6fd" stroke="#b45309" stroke-width="2.5"/>
  <rect x="158" y="90" width="42" height="36" rx="5" fill="#bae6fd" stroke="#b45309" stroke-width="2.5"/>
  <!-- headlight -->
  <circle cx="206" cy="154" r="6" fill="#fef08a" stroke="#b45309" stroke-width="2"/>
  <!-- wheels -->
  <circle cx="72" cy="174" r="20" fill="#1e293b"/>
  <circle cx="72" cy="174" r="9" fill="#cbd5e1"/>
  <circle cx="172" cy="174" r="20" fill="#1e293b"/>
  <circle cx="172" cy="174" r="9" fill="#cbd5e1"/>
</svg>"##,
    ),
    (
        "car",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#e0f2fe"/>
  <rect x="0" y="176" width="240" height="64" fill="#64748b"/>
  <!-- roof -->
  <path d="M62 122 L84 82 Q90 74 102 74 L144 74 Q156 74 164 84 L182 122 Z" fill="#ef4444" stroke="#991b1b" stroke-width="4"/>
  <!-- windows -->
  <path d="M76 118 L92 86 L118 86 L118 118 Z" fill="#bae6fd"/>
  <path d="M126 118 L126 86 L154 86 L170 118 Z" fill="#bae6fd"/>
  <!-- body -->
  <rect x="30" y="118" width="180" height="52" rx="18" fill="#ef4444" stroke="#991b1b" stroke-width="4"/>
  <circle cx="198" cy="140" r="7" fill="#fef08a"/>
  <circle cx="42" cy="140" r="6" fill="#fca5a5"/>
  <!-- wheels -->
  <circle cx="76" cy="172" r="22" fill="#1e293b"/>
  <circle cx="76" cy="172" r="10" fill="#e2e8f0"/>
  <circle cx="166" cy="172" r="22" fill="#1e293b"/>
  <circle cx="166" cy="172" r="10" fill="#e2e8f0"/>
</svg>"##,
    ),
    (
        "cow",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#dcfce7"/>
  <!-- horns & ears -->
  <path d="M74 68 Q62 42 84 48" stroke="#d4a373" stroke-width="10" fill="none" stroke-linecap="round"/>
  <path d="M166 68 Q178 42 156 48" stroke="#d4a373" stroke-width="10" fill="none" stroke-linecap="round"/>
  <ellipse cx="58" cy="90" rx="22" ry="12" transform="rotate(-18 58 90)" fill="#fff" stroke="#1f2937" stroke-width="4"/>
  <ellipse cx="182" cy="90" rx="22" ry="12" transform="rotate(18 182 90)" fill="#fff" stroke="#1f2937" stroke-width="4"/>
  <!-- head -->
  <rect x="64" y="64" width="112" height="114" rx="46" fill="#fff" stroke="#1f2937" stroke-width="4"/>
  <!-- spots -->
  <ellipse cx="86" cy="92" rx="18" ry="14" fill="#1f2937"/>
  <ellipse cx="152" cy="108" rx="15" ry="18" fill="#1f2937"/>
  <!-- eyes -->
  <circle cx="98" cy="106" r="7" fill="#1f2937"/>
  <circle cx="142" cy="106" r="7" fill="#1f2937"/>
  <circle cx="96" cy="104" r="2.5" fill="#fff"/>
  <circle cx="140" cy="104" r="2.5" fill="#fff"/>
  <!-- pink snout -->
  <ellipse cx="120" cy="154" rx="48" ry="30" fill="#fbcfe8" stroke="#1f2937" stroke-width="3.5"/>
  <ellipse cx="102" cy="148" rx="6" ry="9" fill="#9d174d"/>
  <ellipse cx="138" cy="148" rx="6" ry="9" fill="#9d174d"/>
  <path d="M106 168 Q120 178 134 168" stroke="#9d174d" stroke-width="3.5" fill="none" stroke-linecap="round"/>
</svg>"##,
    ),
    (
        "cup",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fef9c3"/>
  <!-- steam -->
  <path d="M96 66 Q88 52 98 40" stroke="#94a3b8" stroke-width="4" fill="none" stroke-linecap="round"/>
  <path d="M120 62 Q112 46 122 34" stroke="#94a3b8" stroke-width="4" fill="none" stroke-linecap="round"/>
  <path d="M144 66 Q136 52 146 40" stroke="#94a3b8" stroke-width="4" fill="none" stroke-linecap="round"/>
  <!-- handle -->
  <path d="M166 100 C200 100 200 156 166 156" stroke="#0284c7" stroke-width="12" fill="none" stroke-linecap="round"/>
  <!-- cup body -->
  <path d="M62 84 L168 84 L158 176 Q156 192 138 192 L92 192 Q74 192 72 176 Z" fill="#38bdf8" stroke="#0284c7" stroke-width="4"/>
  <!-- saucer -->
  <ellipse cx="115" cy="196" rx="74" ry="12" fill="#e0f2fe" stroke="#0284c7" stroke-width="3.5"/>
  <!-- highlight -->
  <path d="M80 102 L86 168" stroke="#bae6fd" stroke-width="6" stroke-linecap="round"/>
</svg>"##,
    ),
    (
        "egg",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fef3c7"/>
  <!-- shadow -->
  <ellipse cx="120" cy="196" rx="56" ry="14" fill="#d97706" fill-opacity="0.22"/>
  <!-- egg -->
  <path d="M120 42 C156 42 174 104 174 140 C174 176 152 194 120 194 C88 194 66 176 66 140 C66 104 84 42 120 42 Z" fill="#fffbeb" stroke="#d97706" stroke-width="4"/>
  <!-- cute speckles & shine -->
  <ellipse cx="96" cy="96" rx="10" ry="20" transform="rotate(18 96 96)" fill="#fff"/>
  <circle cx="144" cy="112" r="5" fill="#f59e0b" fill-opacity="0.45"/>
  <circle cx="152" cy="138" r="7" fill="#f59e0b" fill-opacity="0.4"/>
  <circle cx="132" cy="160" r="4.5" fill="#f59e0b" fill-opacity="0.45"/>
  <circle cx="94" cy="150" r="6" fill="#f59e0b" fill-opacity="0.35"/>
</svg>"##,
    ),
    (
        "fox",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#ecfdf5"/>
  <!-- ears -->
  <polygon points="58,108 66,44 108,84" fill="#ea580c" stroke="#9a3412" stroke-width="3.5"/>
  <polygon points="182,108 174,44 132,84" fill="#ea580c" stroke="#9a3412" stroke-width="3.5"/>
  <polygon points="68,94 72,58 98,84" fill="#fed7aa"/>
  <polygon points="172,94 168,58 142,84" fill="#fed7aa"/>
  <!-- head -->
  <polygon points="48,118 120,66 192,118 158,184 120,196 82,184" fill="#f97316" stroke="#9a3412" stroke-width="4" stroke-linejoin="round"/>
  <!-- white cheeks -->
  <polygon points="48,118 120,152 120,196 82,184" fill="#fff7ed"/>
  <polygon points="192,118 120,152 120,196 158,184" fill="#fff7ed"/>
  <!-- eyes & nose -->
  <circle cx="94" cy="126" r="7" fill="#1f2937"/>
  <circle cx="146" cy="126" r="7" fill="#1f2937"/>
  <circle cx="92" cy="124" r="2.5" fill="#fff"/>
  <circle cx="144" cy="124" r="2.5" fill="#fff"/>
  <ellipse cx="120" cy="176" rx="12" ry="9" fill="#1f2937"/>
</svg>"##,
    ),
    (
        "jam",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fff1f2"/>
  <!-- jar body -->
  <rect x="64" y="78" width="112" height="122" rx="22" fill="#e11d48" stroke="#881337" stroke-width="4"/>
  <!-- jar shine -->
  <rect x="76" y="92" width="12" height="92" rx="6" fill="#fda4af" fill-opacity="0.5"/>
  <!-- label -->
  <rect x="76" y="114" width="88" height="54" rx="10" fill="#fffbeb" stroke="#be123c" stroke-width="2.5"/>
  <!-- strawberry icon on label -->
  <path d="M120 124 C132 124 136 138 120 156 C104 138 108 124 120 124 Z" fill="#e11d48"/>
  <path d="M112 124 L120 128 L128 124 L120 120 Z" fill="#16a34a"/>
  <!-- lid -->
  <path d="M56 72 Q120 50 184 72 L180 88 L60 88 Z" fill="#fda4af" stroke="#881337" stroke-width="3.5"/>
  <rect x="64" y="82" width="112" height="10" rx="4" fill="#fb7185" stroke="#881337" stroke-width="2.5"/>
</svg>"##,
    ),
    (
        "jet",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#bae6fd"/>
  <!-- clouds -->
  <circle cx="52" cy="184" r="22" fill="#fff"/>
  <circle cx="76" cy="180" r="26" fill="#fff"/>
  <circle cx="102" cy="188" r="18" fill="#fff"/>
  <circle cx="176" cy="58" r="18" fill="#fff"/>
  <circle cx="198" cy="54" r="22" fill="#fff"/>
  <!-- tail & wings -->
  <polygon points="48,118 32,84 62,102" fill="#ef4444" stroke="#1e3a8a" stroke-width="3"/>
  <polygon points="104,124 72,174 114,142" fill="#3b82f6" stroke="#1e3a8a" stroke-width="3"/>
  <polygon points="108,112 88,68 126,104" fill="#3b82f6" stroke="#1e3a8a" stroke-width="3"/>
  <!-- fuselage -->
  <path d="M44 126 L168 96 Q204 90 208 102 Q210 114 176 126 L56 142 Z" fill="#f8fafc" stroke="#1e3a8a" stroke-width="3.5"/>
  <!-- cockpit -->
  <path d="M162 100 L188 96 Q192 104 174 108 Z" fill="#38bdf8"/>
  <!-- flame -->
  <polygon points="46,130 22,138 48,140" fill="#f97316"/>
</svg>"##,
    ),
    (
        "key",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fefce8"/>
  <!-- key bow -->
  <circle cx="78" cy="120" r="38" fill="#facc15" stroke="#a16207" stroke-width="5"/>
  <circle cx="78" cy="120" r="15" fill="#fefce8" stroke="#a16207" stroke-width="4"/>
  <!-- key blade -->
  <rect x="114" y="110" width="92" height="20" rx="6" fill="#facc15" stroke="#a16207" stroke-width="4"/>
  <!-- teeth -->
  <rect x="152" y="128" width="14" height="22" rx="3" fill="#facc15" stroke="#a16207" stroke-width="4"/>
  <rect x="178" y="128" width="16" height="30" rx="3" fill="#facc15" stroke="#a16207" stroke-width="4"/>
</svg>"##,
    ),
    (
        "log",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#ecfccb"/>
  <!-- log cylinder -->
  <path d="M48 96 L180 96 C198 96 208 114 208 136 C208 158 198 176 180 176 L48 176 Z" fill="#8d5524" stroke="#4a2c11" stroke-width="4"/>
  <!-- bark lines -->
  <path d="M84 114 L154 114" stroke="#5c3615" stroke-width="4" stroke-linecap="round"/>
  <path d="M104 138 L178 138" stroke="#5c3615" stroke-width="4" stroke-linecap="round"/>
  <path d="M88 158 L146 158" stroke="#5c3615" stroke-width="4" stroke-linecap="round"/>
  <!-- cut end -->
  <ellipse cx="52" cy="136" rx="22" ry="40" fill="#e6ccb2" stroke="#4a2c11" stroke-width="4"/>
  <ellipse cx="52" cy="136" rx="13" ry="25" fill="none" stroke="#b07d50" stroke-width="3"/>
  <ellipse cx="52" cy="136" rx="5" ry="11" fill="none" stroke="#b07d50" stroke-width="2.5"/>
  <!-- little green sprout -->
  <path d="M136 96 Q136 74 148 64" stroke="#15803d" stroke-width="4" fill="none" stroke-linecap="round"/>
  <ellipse cx="158" cy="66" rx="14" ry="8" transform="rotate(-20 158 66)" fill="#4ade80" stroke="#15803d" stroke-width="2.5"/>
  <ellipse cx="128" cy="74" rx="12" ry="7" transform="rotate(24 128 74)" fill="#4ade80" stroke="#15803d" stroke-width="2.5"/>
</svg>"##,
    ),
    (
        "mug",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fff7ed"/>
  <!-- steam -->
  <path d="M92 64 Q84 50 94 36" stroke="#fb923c" stroke-width="4" fill="none" stroke-linecap="round"/>
  <path d="M118 58 Q110 44 120 30" stroke="#fb923c" stroke-width="4" fill="none" stroke-linecap="round"/>
  <!-- handle -->
  <path d="M164 96 C202 96 202 162 164 162" stroke="#c2410c" stroke-width="14" fill="none" stroke-linecap="round"/>
  <!-- mug body -->
  <rect x="54" y="78" width="112" height="114" rx="18" fill="#f97316" stroke="#c2410c" stroke-width="4"/>
  <!-- stripes -->
  <rect x="56" y="114" width="108" height="16" fill="#fed7aa"/>
  <rect x="56" y="148" width="108" height="16" fill="#fed7aa"/>
  <!-- cocoa top -->
  <ellipse cx="110" cy="80" rx="54" ry="12" fill="#7c2d12" stroke="#c2410c" stroke-width="3"/>
  <!-- marshmallows -->
  <circle cx="94" cy="78" r="8" fill="#fff"/>
  <circle cx="114" cy="82" r="8" fill="#fff"/>
  <circle cx="130" cy="77" r="7" fill="#fff"/>
</svg>"##,
    ),
    (
        "net",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#e0f2fe"/>
  <!-- handle -->
  <line x1="46" y1="196" x2="122" y2="120" stroke="#b45309" stroke-width="12" stroke-linecap="round"/>
  <!-- net bag -->
  <path d="M114 96 C140 50 198 62 198 110 C198 152 154 176 128 154 L106 116 Z" fill="#fff" fill-opacity="0.7" stroke="#0284c7" stroke-width="4"/>
  <!-- mesh lines -->
  <g stroke="#38bdf8" stroke-width="2.5">
    <line x1="126" y1="84" x2="188" y2="126"/>
    <line x1="118" y1="104" x2="174" y2="148"/>
    <line x1="146" y1="74" x2="196" y2="108"/>
    <line x1="168" y1="72" x2="132" y2="146"/>
    <line x1="186" y1="88" x2="152" y2="158"/>
  </g>
  <!-- hoop -->
  <ellipse cx="122" cy="112" rx="16" ry="30" transform="rotate(-45 122 112)" fill="none" stroke="#0369a1" stroke-width="6"/>
</svg>"##,
    ),
    (
        "nut",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fef3c7"/>
  <!-- stem -->
  <path d="M120 56 Q124 36 138 34" stroke="#5c3615" stroke-width="8" fill="none" stroke-linecap="round"/>
  <!-- acorn body -->
  <path d="M72 108 C72 162 96 196 120 202 C144 196 168 162 168 108 Z" fill="#d97706" stroke="#78350f" stroke-width="4"/>
  <!-- highlight -->
  <path d="M92 126 Q92 158 106 176" stroke="#fde68a" stroke-width="7" fill="none" stroke-linecap="round"/>
  <!-- acorn cap -->
  <path d="M58 110 C58 72 86 56 120 56 C154 56 182 72 182 110 Z" fill="#78350f" stroke="#451a03" stroke-width="4"/>
  <!-- cap texture -->
  <g stroke="#b45309" stroke-width="2.5">
    <line x1="78" y1="82" x2="104" y2="108"/>
    <line x1="106" y1="64" x2="144" y2="108"/>
    <line x1="142" y1="66" x2="174" y2="102"/>
    <line x1="162" y1="80" x2="134" y2="108"/>
    <line x1="132" y1="64" x2="92" y2="108"/>
  </g>
</svg>"##,
    ),
    (
        "owl",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#e0e7ff"/>
  <!-- branch -->
  <line x1="26" y1="192" x2="214" y2="184" stroke="#78350f" stroke-width="12" stroke-linecap="round"/>
  <!-- body -->
  <ellipse cx="120" cy="130" rx="54" ry="62" fill="#92400e" stroke="#451a03" stroke-width="4"/>
  <!-- ear tufts -->
  <polygon points="74,84 68,48 100,72" fill="#92400e" stroke="#451a03" stroke-width="3.5"/>
  <polygon points="166,84 172,48 140,72" fill="#92400e" stroke="#451a03" stroke-width="3.5"/>
  <!-- belly -->
  <ellipse cx="120" cy="152" rx="34" ry="34" fill="#fde68a"/>
  <!-- wings -->
  <ellipse cx="70" cy="138" rx="16" ry="34" fill="#78350f"/>
  <ellipse cx="170" cy="138" rx="16" ry="34" fill="#78350f"/>
  <!-- big eyes -->
  <circle cx="98" cy="104" r="22" fill="#fff" stroke="#451a03" stroke-width="3.5"/>
  <circle cx="142" cy="104" r="22" fill="#fff" stroke="#451a03" stroke-width="3.5"/>
  <circle cx="98" cy="104" r="10" fill="#1f2937"/>
  <circle cx="142" cy="104" r="10" fill="#1f2937"/>
  <circle cx="95" cy="100" r="3.5" fill="#fff"/>
  <circle cx="139" cy="100" r="3.5" fill="#fff"/>
  <!-- beak -->
  <polygon points="112,118 128,118 120,134" fill="#f59e0b" stroke="#b45309" stroke-width="2"/>
</svg>"##,
    ),
    (
        "pan",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fef2f2"/>
  <!-- handle -->
  <rect x="148" y="112" width="74" height="18" rx="9" fill="#374151" stroke="#111827" stroke-width="3"/>
  <circle cx="208" cy="121" r="4" fill="#fef2f2"/>
  <!-- pan circle -->
  <circle cx="100" cy="122" r="64" fill="#1f2937" stroke="#111827" stroke-width="5"/>
  <circle cx="100" cy="122" r="52" fill="#374151"/>
  <!-- fried egg inside -->
  <path d="M84 96 C106 86 132 100 130 124 C128 148 96 156 78 142 C64 130 68 104 84 96 Z" fill="#fff"/>
  <circle cx="102" cy="122" r="17" fill="#facc15" stroke="#eab308" stroke-width="2"/>
  <circle cx="96" cy="116" r="4" fill="#fef9c3"/>
</svg>"##,
    ),
    (
        "pie",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fffbeb"/>
  <!-- steam -->
  <path d="M96 76 Q90 60 100 48" stroke="#d97706" stroke-width="3.5" fill="none" stroke-linecap="round"/>
  <path d="M124 70 Q118 54 128 42" stroke="#d97706" stroke-width="3.5" fill="none" stroke-linecap="round"/>
  <path d="M150 76 Q144 60 154 48" stroke="#d97706" stroke-width="3.5" fill="none" stroke-linecap="round"/>
  <!-- pie tin -->
  <polygon points="40,136 200,136 184,186 56,186" fill="#cbd5e1" stroke="#475569" stroke-width="4"/>
  <!-- crust dome -->
  <path d="M40 136 Q120 72 200 136 Z" fill="#f59e0b" stroke="#92400e" stroke-width="4"/>
  <!-- lattice strips -->
  <path d="M76 114 L106 134 M104 102 L144 134 M136 104 L172 132" stroke="#b45309" stroke-width="4" stroke-linecap="round"/>
  <path d="M164 114 L134 134 M136 102 L96 134 M104 104 L68 132" stroke="#b45309" stroke-width="4" stroke-linecap="round"/>
  <!-- scalloped rim -->
  <rect x="34" y="128" width="172" height="16" rx="8" fill="#fbbf24" stroke="#92400e" stroke-width="3.5"/>
</svg>"##,
    ),
    (
        "pot",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#f0f9ff"/>
  <!-- handles -->
  <rect x="30" y="106" width="28" height="16" rx="8" fill="#475569"/>
  <rect x="182" y="106" width="28" height="16" rx="8" fill="#475569"/>
  <!-- pot body -->
  <rect x="52" y="96" width="136" height="96" rx="18" fill="#64748b" stroke="#1e293b" stroke-width="4"/>
  <!-- shine -->
  <rect x="68" y="112" width="12" height="64" rx="6" fill="#cbd5e1" fill-opacity="0.6"/>
  <!-- lid -->
  <path d="M46 96 Q120 62 194 96 Z" fill="#94a3b8" stroke="#1e293b" stroke-width="4"/>
  <!-- lid knob -->
  <circle cx="120" cy="68" r="11" fill="#ef4444" stroke="#1e293b" stroke-width="3.5"/>
</svg>"##,
    ),
    (
        "rug",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fef3c7"/>
  <!-- fringe -->
  <g stroke="#d97706" stroke-width="4" stroke-linecap="round">
    <line x1="36" y1="84" x2="22" y2="84"/>
    <line x1="36" y1="102" x2="22" y2="102"/>
    <line x1="36" y1="120" x2="22" y2="120"/>
    <line x1="36" y1="138" x2="22" y2="138"/>
    <line x1="36" y1="156" x2="22" y2="156"/>
    <line x1="204" y1="84" x2="218" y2="84"/>
    <line x1="204" y1="102" x2="218" y2="102"/>
    <line x1="204" y1="120" x2="218" y2="120"/>
    <line x1="204" y1="138" x2="218" y2="138"/>
    <line x1="204" y1="156" x2="218" y2="156"/>
  </g>
  <!-- rug rectangle -->
  <rect x="38" y="68" width="164" height="104" rx="10" fill="#e76f51" stroke="#9a3412" stroke-width="4"/>
  <!-- decorative inner bands -->
  <rect x="52" y="80" width="136" height="80" rx="6" fill="#2a9d8f"/>
  <rect x="68" y="94" width="104" height="52" rx="4" fill="#f4a261"/>
  <polygon points="120,100 144,120 120,140 96,120" fill="#fef3c7"/>
</svg>"##,
    ),
    (
        "tub",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#e0f2fe"/>
  <!-- bubbles -->
  <circle cx="80" cy="96" r="20" fill="#fff" stroke="#7dd3fc" stroke-width="3"/>
  <circle cx="114" cy="86" r="24" fill="#fff" stroke="#7dd3fc" stroke-width="3"/>
  <circle cx="150" cy="94" r="20" fill="#fff" stroke="#7dd3fc" stroke-width="3"/>
  <circle cx="136" cy="54" r="10" fill="#fff" stroke="#7dd3fc" stroke-width="2.5"/>
  <circle cx="96" cy="58" r="8" fill="#fff" stroke="#7dd3fc" stroke-width="2.5"/>
  <!-- faucet -->
  <path d="M188 112 L188 76 Q188 64 174 64 L166 64" stroke="#64748b" stroke-width="8" fill="none" stroke-linecap="round"/>
  <!-- tub feet -->
  <path d="M68 180 L60 198 M172 180 L180 198" stroke="#94a3b8" stroke-width="9" stroke-linecap="round"/>
  <!-- tub body -->
  <path d="M36 112 L204 112 L192 164 Q186 184 162 184 L78 184 Q54 184 48 164 Z" fill="#fff" stroke="#0284c7" stroke-width="4"/>
  <rect x="28" y="106" width="184" height="14" rx="7" fill="#bae6fd" stroke="#0284c7" stroke-width="3.5"/>
</svg>"##,
    ),
    (
        "web",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#312e81"/>
  <!-- radial lines -->
  <g stroke="#e0e7ff" stroke-width="2.5">
    <line x1="120" y1="24" x2="120" y2="216"/>
    <line x1="24" y1="120" x2="216" y2="120"/>
    <line x1="52" y1="52" x2="188" y2="188"/>
    <line x1="188" y1="52" x2="52" y2="188"/>
  </g>
  <!-- concentric rings -->
  <polygon points="120,92 140,100 148,120 140,140 120,148 100,140 92,120 100,100" fill="none" stroke="#c7d2fe" stroke-width="2.5"/>
  <polygon points="120,64 160,80 176,120 160,160 120,176 80,160 64,120 80,80" fill="none" stroke="#c7d2fe" stroke-width="2.5"/>
  <polygon points="120,38 178,62 202,120 178,178 120,202 62,178 38,120 62,62" fill="none" stroke="#c7d2fe" stroke-width="2.5"/>
  <!-- cute spider -->
  <circle cx="156" cy="144" r="14" fill="#111827"/>
  <circle cx="150" cy="141" r="3" fill="#fff"/>
  <circle cx="161" cy="141" r="3" fill="#fff"/>
</svg>"##,
    ),

    // ==================== 25 NEW 4-LETTER WORDS ====================
    (
        "bell",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fefce8"/>
  <!-- clapper -->
  <circle cx="120" cy="186" r="16" fill="#d97706" stroke="#92400e" stroke-width="4"/>
  <!-- bell body -->
  <path d="M120 48 C82 48 64 82 64 128 L46 172 L194 172 L176 128 C176 82 158 48 120 48 Z" fill="#facc15" stroke="#a16207" stroke-width="5" stroke-linejoin="round"/>
  <!-- rim -->
  <rect x="42" y="164" width="156" height="16" rx="8" fill="#eab308" stroke="#a16207" stroke-width="4"/>
  <!-- top ring -->
  <circle cx="120" cy="40" r="12" fill="none" stroke="#a16207" stroke-width="6"/>
  <!-- shine -->
  <path d="M90 82 Q82 110 80 140" stroke="#fef9c3" stroke-width="7" fill="none" stroke-linecap="round"/>
</svg>"##,
    ),
    (
        "boat",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#dbeafe"/>
  <!-- mast -->
  <line x1="118" y1="38" x2="118" y2="152" stroke="#78350f" stroke-width="7" stroke-linecap="round"/>
  <!-- sails -->
  <polygon points="114,44 58,142 114,142" fill="#fff" stroke="#1e40af" stroke-width="3.5"/>
  <polygon points="124,56 178,142 124,142" fill="#ef4444" stroke="#991b1b" stroke-width="3.5"/>
  <!-- hull -->
  <polygon points="36,152 204,152 182,190 58,190" fill="#1d4ed8" stroke="#1e3a8a" stroke-width="4" stroke-linejoin="round"/>
  <!-- waves -->
  <path d="M0 190 Q30 176 60 190 T120 190 T180 190 T240 190 L240 240 L0 240 Z" fill="#38bdf8"/>
</svg>"##,
    ),
    (
        "bone",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#dcfce7"/>
  <g transform="rotate(-18 120 120)">
    <circle cx="58" cy="104" r="22" fill="#fffbeb" stroke="#a8a29e" stroke-width="4"/>
    <circle cx="58" cy="136" r="22" fill="#fffbeb" stroke="#a8a29e" stroke-width="4"/>
    <circle cx="182" cy="104" r="22" fill="#fffbeb" stroke="#a8a29e" stroke-width="4"/>
    <circle cx="182" cy="136" r="22" fill="#fffbeb" stroke="#a8a29e" stroke-width="4"/>
    <rect x="64" y="104" width="112" height="32" fill="#fffbeb"/>
    <line x1="68" y1="104" x2="172" y2="104" stroke="#a8a29e" stroke-width="4"/>
    <line x1="68" y1="136" x2="172" y2="136" stroke="#a8a29e" stroke-width="4"/>
  </g>
</svg>"##,
    ),
    (
        "boot",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#e0f2fe"/>
  <!-- puddle -->
  <ellipse cx="122" cy="196" rx="84" ry="14" fill="#38bdf8"/>
  <!-- boot -->
  <path d="M72 48 L142 48 L142 138 L184 148 Q202 154 202 174 L202 186 L68 186 L68 56 Z" fill="#facc15" stroke="#a16207" stroke-width="4.5" stroke-linejoin="round"/>
  <!-- sole -->
  <rect x="64" y="178" width="142" height="14" rx="6" fill="#1e293b"/>
  <!-- top cuff -->
  <rect x="66" y="44" width="82" height="16" rx="6" fill="#ef4444" stroke="#991b1b" stroke-width="3"/>
</svg>"##,
    ),
    (
        "bowl",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fff7ed"/>
  <!-- spoon -->
  <line x1="146" y1="106" x2="188" y2="54" stroke="#94a3b8" stroke-width="10" stroke-linecap="round"/>
  <!-- bowl -->
  <path d="M36 106 L204 106 C204 166 168 192 120 192 C72 192 36 166 36 106 Z" fill="#2a9d8f" stroke="#1b6b62" stroke-width="4.5"/>
  <!-- stripe -->
  <path d="M46 134 L194 134" stroke="#fef3c7" stroke-width="12"/>
  <!-- rim -->
  <ellipse cx="120" cy="106" rx="84" ry="16" fill="#e0f2f1" stroke="#1b6b62" stroke-width="4"/>
</svg>"##,
    ),
    (
        "coat",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#f0f9ff"/>
  <!-- sleeves -->
  <polygon points="74,64 34,154 62,164 84,104" fill="#dc2626" stroke="#7f1d1d" stroke-width="4" stroke-linejoin="round"/>
  <polygon points="166,64 206,154 178,164 156,104" fill="#dc2626" stroke="#7f1d1d" stroke-width="4" stroke-linejoin="round"/>
  <!-- body -->
  <polygon points="74,64 166,64 178,198 62,198" fill="#ef4444" stroke="#7f1d1d" stroke-width="4" stroke-linejoin="round"/>
  <!-- collar -->
  <polygon points="94,48 120,86 78,76" fill="#fca5a5" stroke="#7f1d1d" stroke-width="3"/>
  <polygon points="146,48 120,86 162,76" fill="#fca5a5" stroke="#7f1d1d" stroke-width="3"/>
  <!-- center line & buttons -->
  <line x1="120" y1="86" x2="120" y2="198" stroke="#7f1d1d" stroke-width="3.5"/>
  <circle cx="108" cy="116" r="6" fill="#fef08a" stroke="#7f1d1d" stroke-width="2"/>
  <circle cx="108" cy="144" r="6" fill="#fef08a" stroke="#7f1d1d" stroke-width="2"/>
  <circle cx="108" cy="172" r="6" fill="#fef08a" stroke="#7f1d1d" stroke-width="2"/>
</svg>"##,
    ),
    (
        "crab",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fef3c7"/>
  <!-- legs -->
  <g stroke="#b91c1c" stroke-width="6" stroke-linecap="round" fill="none">
    <path d="M68 144 L38 158 L32 178"/>
    <path d="M74 158 L48 176 L46 194"/>
    <path d="M172 144 L202 158 L208 178"/>
    <path d="M166 158 L192 176 L194 194"/>
    <path d="M78 122 L54 88"/>
    <path d="M162 122 L186 88"/>
  </g>
  <!-- claws -->
  <path d="M48 92 C28 74 44 46 66 58 L54 74 L72 72 C74 88 58 98 48 92 Z" fill="#ef4444" stroke="#991b1b" stroke-width="3.5"/>
  <path d="M192 92 C212 74 196 46 174 58 L186 74 L168 72 C166 88 182 98 192 92 Z" fill="#ef4444" stroke="#991b1b" stroke-width="3.5"/>
  <!-- eye stalks -->
  <line x1="98" y1="108" x2="94" y2="82" stroke="#b91c1c" stroke-width="5"/>
  <line x1="142" y1="108" x2="146" y2="82" stroke="#b91c1c" stroke-width="5"/>
  <circle cx="94" cy="78" r="10" fill="#fff" stroke="#991b1b" stroke-width="3"/>
  <circle cx="146" cy="78" r="10" fill="#fff" stroke="#991b1b" stroke-width="3"/>
  <circle cx="94" cy="78" r="4.5" fill="#111"/>
  <circle cx="146" cy="78" r="4.5" fill="#111"/>
  <!-- body -->
  <ellipse cx="120" cy="140" rx="58" ry="40" fill="#ef4444" stroke="#991b1b" stroke-width="4"/>
  <path d="M104 148 Q120 162 136 148" stroke="#7f1d1d" stroke-width="3.5" fill="none" stroke-linecap="round"/>
</svg>"##,
    ),
    (
        "deer",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#ecfdf5"/>
  <!-- antlers -->
  <g stroke="#78350f" stroke-width="7" stroke-linecap="round" fill="none">
    <path d="M96 80 L76 38 M84 56 L62 52 M88 64 L96 44"/>
    <path d="M144 80 L164 38 M156 56 L178 52 M152 64 L144 44"/>
  </g>
  <!-- ears -->
  <ellipse cx="64" cy="102" rx="22" ry="12" transform="rotate(-20 64 102)" fill="#b45309" stroke="#78350f" stroke-width="3.5"/>
  <ellipse cx="176" cy="102" rx="22" ry="12" transform="rotate(20 176 102)" fill="#b45309" stroke="#78350f" stroke-width="3.5"/>
  <!-- head -->
  <ellipse cx="120" cy="134" rx="48" ry="56" fill="#d97706" stroke="#78350f" stroke-width="4"/>
  <!-- muzzle -->
  <ellipse cx="120" cy="166" rx="28" ry="22" fill="#fde68a"/>
  <!-- eyes & nose -->
  <circle cx="98" cy="126" r="7" fill="#1f2937"/>
  <circle cx="142" cy="126" r="7" fill="#1f2937"/>
  <circle cx="96" cy="124" r="2.5" fill="#fff"/>
  <circle cx="140" cy="124" r="2.5" fill="#fff"/>
  <ellipse cx="120" cy="158" rx="11" ry="8" fill="#1f2937"/>
  <path d="M110 172 Q120 180 130 172" stroke="#78350f" stroke-width="3" fill="none" stroke-linecap="round"/>
</svg>"##,
    ),
    (
        "door",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fef3c7"/>
  <!-- frame -->
  <rect x="54" y="28" width="132" height="184" rx="8" fill="#78350f"/>
  <!-- door panel -->
  <rect x="66" y="40" width="108" height="172" rx="4" fill="#b45309"/>
  <!-- upper & lower panels -->
  <rect x="82" y="56" width="76" height="58" rx="6" fill="#d97706" stroke="#78350f" stroke-width="3"/>
  <rect x="82" y="132" width="76" height="62" rx="6" fill="#d97706" stroke="#78350f" stroke-width="3"/>
  <!-- doorknob -->
  <circle cx="156" cy="126" r="9" fill="#facc15" stroke="#78350f" stroke-width="3"/>
</svg>"##,
    ),
    (
        "drum",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fffbeb"/>
  <!-- drumsticks -->
  <line x1="48" y1="44" x2="112" y2="96" stroke="#b45309" stroke-width="7" stroke-linecap="round"/>
  <circle cx="114" cy="98" r="8" fill="#fde68a" stroke="#b45309" stroke-width="2.5"/>
  <line x1="192" y1="44" x2="128" y2="96" stroke="#b45309" stroke-width="7" stroke-linecap="round"/>
  <circle cx="126" cy="98" r="8" fill="#fde68a" stroke="#b45309" stroke-width="2.5"/>
  <!-- drum body -->
  <rect x="46" y="100" width="148" height="86" rx="14" fill="#ef4444" stroke="#991b1b" stroke-width="4"/>
  <!-- zigzag -->
  <polyline points="48,176 74,116 100,176 126,116 152,176 178,116 192,162" fill="none" stroke="#facc15" stroke-width="6" stroke-linejoin="round"/>
  <!-- drumhead -->
  <ellipse cx="120" cy="102" rx="74" ry="20" fill="#fef3c7" stroke="#991b1b" stroke-width="4"/>
</svg>"##,
    ),
    (
        "fire",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#1e1b4b"/>
  <!-- logs -->
  <rect x="46" y="170" width="148" height="22" rx="10" transform="rotate(12 120 181)" fill="#92400e" stroke="#451a03" stroke-width="3"/>
  <rect x="46" y="170" width="148" height="22" rx="10" transform="rotate(-12 120 181)" fill="#78350f" stroke="#451a03" stroke-width="3"/>
  <!-- outer flame -->
  <path d="M120 34 C154 78 176 112 172 146 C168 174 146 184 120 184 C94 184 72 174 68 146 C64 112 86 78 120 34 Z" fill="#f97316"/>
  <!-- middle flame -->
  <path d="M120 72 C142 104 156 126 152 150 C148 170 136 178 120 178 C104 178 92 170 88 150 C84 126 98 104 120 72 Z" fill="#facc15"/>
  <!-- inner core -->
  <path d="M120 116 C132 134 138 148 134 164 C132 172 126 176 120 176 C114 176 108 172 106 164 C102 148 108 134 120 116 Z" fill="#fef9c3"/>
</svg>"##,
    ),
    (
        "flag",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#dbeafe"/>
  <!-- flagpole -->
  <line x1="62" y1="38" x2="62" y2="206" stroke="#64748b" stroke-width="10" stroke-linecap="round"/>
  <circle cx="62" cy="36" r="10" fill="#facc15" stroke="#a16207" stroke-width="3"/>
  <!-- waving flag -->
  <path d="M68 50 Q114 38 148 54 T198 54 L198 132 Q164 144 130 128 T68 130 Z" fill="#ef4444" stroke="#991b1b" stroke-width="4"/>
  <!-- yellow stripe & star -->
  <path d="M68 82 Q114 70 148 86 T198 86 L198 104 Q164 114 130 98 T68 100 Z" fill="#facc15"/>
</svg>"##,
    ),
    (
        "fork",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#f1f5f9"/>
  <!-- tines -->
  <g stroke="#475569" stroke-width="8" stroke-linecap="round">
    <line x1="94" y1="38" x2="94" y2="98"/>
    <line x1="111" y1="38" x2="111" y2="98"/>
    <line x1="129" y1="38" x2="129" y2="98"/>
    <line x1="146" y1="38" x2="146" y2="98"/>
  </g>
  <!-- head & handle -->
  <path d="M90 92 L150 92 Q150 120 128 124 L132 198 Q132 208 120 208 Q108 208 108 198 L112 124 Q90 120 90 92 Z" fill="#94a3b8" stroke="#475569" stroke-width="4"/>
</svg>"##,
    ),
    (
        "gift",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fdf2f8"/>
  <!-- box -->
  <rect x="52" y="96" width="136" height="104" rx="10" fill="#f43f5e" stroke="#9f1239" stroke-width="4"/>
  <!-- lid -->
  <rect x="44" y="76" width="152" height="28" rx="8" fill="#fb7185" stroke="#9f1239" stroke-width="4"/>
  <!-- ribbon -->
  <rect x="108" y="76" width="24" height="124" fill="#facc15"/>
  <rect x="52" y="136" width="136" height="22" fill="#facc15"/>
  <!-- bow -->
  <ellipse cx="96" cy="60" rx="26" ry="16" transform="rotate(-20 96 60)" fill="#facc15" stroke="#a16207" stroke-width="3.5"/>
  <ellipse cx="144" cy="60" rx="26" ry="16" transform="rotate(20 144 60)" fill="#facc15" stroke="#a16207" stroke-width="3.5"/>
  <circle cx="120" cy="70" r="10" fill="#eab308" stroke="#a16207" stroke-width="3"/>
</svg>"##,
    ),
    (
        "goat",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#ecfccb"/>
  <!-- curved horns -->
  <path d="M92 78 Q72 34 48 52" stroke="#78716c" stroke-width="11" fill="none" stroke-linecap="round"/>
  <path d="M148 78 Q168 34 192 52" stroke="#78716c" stroke-width="11" fill="none" stroke-linecap="round"/>
  <!-- ears -->
  <ellipse cx="64" cy="100" rx="22" ry="10" transform="rotate(-12 64 100)" fill="#e7e5e4" stroke="#57534e" stroke-width="3.5"/>
  <ellipse cx="176" cy="100" rx="22" ry="10" transform="rotate(12 176 100)" fill="#e7e5e4" stroke="#57534e" stroke-width="3.5"/>
  <!-- goatee -->
  <polygon points="104,174 136,174 120,208" fill="#d6d3d1" stroke="#57534e" stroke-width="3.5"/>
  <!-- head -->
  <ellipse cx="120" cy="128" rx="46" ry="54" fill="#f5f5f4" stroke="#57534e" stroke-width="4"/>
  <!-- eyes & nose -->
  <circle cx="100" cy="118" r="6.5" fill="#1c1917"/>
  <circle cx="140" cy="118" r="6.5" fill="#1c1917"/>
  <ellipse cx="120" cy="154" rx="14" ry="9" fill="#fca5a5" stroke="#57534e" stroke-width="2.5"/>
  <path d="M108 166 Q120 174 132 166" stroke="#57534e" stroke-width="3" fill="none" stroke-linecap="round"/>
</svg>"##,
    ),
    (
        "king",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#f3e8ff"/>
  <!-- crown -->
  <polygon points="36,166 50,74 92,118 120,54 148,118 190,74 204,166" fill="#facc15" stroke="#a16207" stroke-width="5" stroke-linejoin="round"/>
  <!-- crown band -->
  <rect x="36" y="156" width="168" height="26" rx="8" fill="#eab308" stroke="#a16207" stroke-width="4"/>
  <!-- crown tips -->
  <circle cx="50" cy="70" r="9" fill="#fef08a" stroke="#a16207" stroke-width="3"/>
  <circle cx="120" cy="50" r="11" fill="#fef08a" stroke="#a16207" stroke-width="3"/>
  <circle cx="190" cy="70" r="9" fill="#fef08a" stroke="#a16207" stroke-width="3"/>
  <!-- jewels -->
  <circle cx="80" cy="169" r="7" fill="#ef4444"/>
  <circle cx="120" cy="169" r="8" fill="#3b82f6"/>
  <circle cx="160" cy="169" r="7" fill="#22c55e"/>
</svg>"##,
    ),
    (
        "kite",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#bae6fd"/>
  <!-- tail string -->
  <path d="M120 162 Q104 184 128 198 T112 228" stroke="#475569" stroke-width="3.5" fill="none"/>
  <!-- tail bows -->
  <polygon points="104,180 122,186 104,192" fill="#facc15"/>
  <polygon points="134,198 118,204 134,210" fill="#22c55e"/>
  <!-- diamond kite -->
  <polygon points="120,30 178,94 120,164 62,94" fill="#ef4444" stroke="#1e293b" stroke-width="4" stroke-linejoin="round"/>
  <polygon points="120,30 178,94 120,94" fill="#facc15"/>
  <polygon points="120,94 62,94 120,164" fill="#38bdf8"/>
  <!-- crossbars -->
  <line x1="120" y1="30" x2="120" y2="164" stroke="#1e293b" stroke-width="3"/>
  <line x1="62" y1="94" x2="178" y2="94" stroke="#1e293b" stroke-width="3"/>
</svg>"##,
    ),
    (
        "lamp",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#eef2ff"/>
  <!-- glow -->
  <polygon points="64,126 176,126 206,204 34,204" fill="#fef08a" fill-opacity="0.45"/>
  <!-- stand -->
  <rect x="112" y="124" width="16" height="68" fill="#64748b"/>
  <ellipse cx="120" cy="194" rx="44" ry="12" fill="#475569" stroke="#1e293b" stroke-width="3.5"/>
  <!-- shade -->
  <polygon points="74,48 166,48 190,126 50,126" fill="#f4a261" stroke="#9a3412" stroke-width="4" stroke-linejoin="round"/>
  <!-- pull chain -->
  <line x1="146" y1="126" x2="146" y2="152" stroke="#eab308" stroke-width="3"/>
  <circle cx="146" cy="155" r="5" fill="#eab308"/>
</svg>"##,
    ),
    (
        "leaf",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fefce8"/>
  <!-- stem -->
  <path d="M52 194 Q80 170 96 154" stroke="#15803d" stroke-width="8" fill="none" stroke-linecap="round"/>
  <!-- leaf blade -->
  <path d="M68 172 C50 106 104 42 192 46 C196 134 132 190 68 172 Z" fill="#22c55e" stroke="#15803d" stroke-width="4.5"/>
  <!-- veins -->
  <path d="M72 168 L178 60" stroke="#15803d" stroke-width="4" stroke-linecap="round"/>
  <path d="M104 136 L102 102 M132 108 L130 78 M108 132 L144 134 M134 106 L166 108" stroke="#15803d" stroke-width="3.5" stroke-linecap="round"/>
</svg>"##,
    ),
    (
        "lion",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fef3c7"/>
  <!-- fluffy mane -->
  <g fill="#d97706" stroke="#92400e" stroke-width="3">
    <circle cx="120" cy="54" r="24"/>
    <circle cx="164" cy="70" r="24"/>
    <circle cx="186" cy="114" r="24"/>
    <circle cx="172" cy="160" r="24"/>
    <circle cx="132" cy="184" r="24"/>
    <circle cx="88" cy="176" r="24"/>
    <circle cx="58" cy="140" r="24"/>
    <circle cx="62" cy="92" r="24"/>
    <circle cx="84" cy="60" r="24"/>
  </g>
  <!-- ears -->
  <circle cx="78" cy="82" r="14" fill="#fbbf24" stroke="#92400e" stroke-width="3"/>
  <circle cx="162" cy="82" r="14" fill="#fbbf24" stroke="#92400e" stroke-width="3"/>
  <!-- face -->
  <circle cx="120" cy="122" r="52" fill="#fcd34d" stroke="#92400e" stroke-width="3.5"/>
  <!-- eyes, nose, smile -->
  <circle cx="102" cy="114" r="6.5" fill="#1f2937"/>
  <circle cx="138" cy="114" r="6.5" fill="#1f2937"/>
  <polygon points="110,128 130,128 120,140" fill="#92400e"/>
  <path d="M104 146 Q112 154 120 144 Q128 154 136 146" stroke="#78350f" stroke-width="3.5" fill="none" stroke-linecap="round"/>
</svg>"##,
    ),
    (
        "lock",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#f1f5f9"/>
  <!-- shackle -->
  <path d="M84 106 L84 74 C84 48 156 48 156 74 L156 106" fill="none" stroke="#64748b" stroke-width="18" stroke-linecap="round"/>
  <!-- body -->
  <rect x="54" y="102" width="132" height="100" rx="18" fill="#facc15" stroke="#a16207" stroke-width="5"/>
  <!-- keyhole -->
  <circle cx="120" cy="144" r="13" fill="#1e293b"/>
  <polygon points="112,150 128,150 132,178 108,178" fill="#1e293b"/>
</svg>"##,
    ),
    (
        "nest",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#e0f2fe"/>
  <!-- eggs -->
  <ellipse cx="94" cy="112" rx="18" ry="24" transform="rotate(-12 94 112)" fill="#7dd3fc" stroke="#0369a1" stroke-width="3"/>
  <ellipse cx="146" cy="112" rx="18" ry="24" transform="rotate(12 146 112)" fill="#7dd3fc" stroke="#0369a1" stroke-width="3"/>
  <ellipse cx="120" cy="106" rx="19" ry="26" fill="#bae6fd" stroke="#0369a1" stroke-width="3"/>
  <!-- nest bowl -->
  <path d="M36 124 C42 178 78 194 120 194 C162 194 198 178 204 124 Q120 144 36 124 Z" fill="#92400e" stroke="#451a03" stroke-width="4"/>
  <!-- woven twigs -->
  <g stroke="#d97706" stroke-width="4" stroke-linecap="round">
    <path d="M52 142 Q120 164 188 142" fill="none"/>
    <path d="M64 164 Q120 182 176 164" fill="none"/>
    <line x1="42" y1="134" x2="86" y2="156"/>
    <line x1="198" y1="134" x2="154" y2="156"/>
  </g>
</svg>"##,
    ),
    (
        "pear",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fefce8"/>
  <!-- stem & leaf -->
  <path d="M120 62 Q122 40 134 34" stroke="#78350f" stroke-width="7" fill="none" stroke-linecap="round"/>
  <ellipse cx="148" cy="52" rx="20" ry="10" transform="rotate(-24 148 52)" fill="#22c55e" stroke="#15803d" stroke-width="3"/>
  <!-- pear body -->
  <path d="M120 60 C142 60 150 86 154 108 C162 126 174 140 174 160 C174 186 150 202 120 202 C90 202 66 186 66 160 C66 140 78 126 86 108 C90 86 98 60 120 60 Z" fill="#a3e635" stroke="#4d7c0f" stroke-width="4.5"/>
  <!-- shine -->
  <path d="M90 144 Q88 168 102 180" stroke="#ecfccb" stroke-width="8" fill="none" stroke-linecap="round"/>
</svg>"##,
    ),
    (
        "ring",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#fdf2f8"/>
  <!-- gold band -->
  <circle cx="120" cy="144" r="54" fill="none" stroke="#facc15" stroke-width="18"/>
  <circle cx="120" cy="144" r="63" fill="none" stroke="#a16207" stroke-width="3.5"/>
  <circle cx="120" cy="144" r="45" fill="none" stroke="#a16207" stroke-width="3.5"/>
  <!-- diamond gem -->
  <polygon points="120,94 86,62 100,40 140,40 154,62" fill="#38bdf8" stroke="#0369a1" stroke-width="4" stroke-linejoin="round"/>
  <polyline points="86,62 154,62" stroke="#bae6fd" stroke-width="3"/>
  <polyline points="100,40 112,62 120,94 128,62 140,40" fill="none" stroke="#bae6fd" stroke-width="2.5"/>
</svg>"##,
    ),
    (
        "star",
        r##"<svg viewBox="0 0 240 240" xmlns="http://www.w3.org/2000/svg">
  <rect width="240" height="240" fill="#1e293b"/>
  <!-- sparkles -->
  <circle cx="44" cy="54" r="4" fill="#fef08a"/>
  <circle cx="196" cy="64" r="5" fill="#fef08a"/>
  <circle cx="188" cy="186" r="4" fill="#fef08a"/>
  <!-- big star -->
  <polygon points="120,30 146,88 210,94 162,136 176,198 120,166 64,198 78,136 30,94 94,88" fill="#facc15" stroke="#ca8a04" stroke-width="5" stroke-linejoin="round"/>
  <!-- cute face -->
  <circle cx="104" cy="118" r="6" fill="#1e293b"/>
  <circle cx="136" cy="118" r="6" fill="#1e293b"/>
  <path d="M108 134 Q120 146 132 134" stroke="#1e293b" stroke-width="3.5" fill="none" stroke-linecap="round"/>
</svg>"##,
    ),
];
