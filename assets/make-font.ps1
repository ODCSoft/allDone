# Draws the allDone typeface and the font of the Pixel Art theme, and writes allDone.ttf and pixel.ttf next to this file.
# Run it after changing a letter:  powershell -ExecutionPolicy Bypass -File assets\make-font.ps1
#
# One letter per line: letter (or U+code), width, then its outlines as x,y points.
# "|" starts an outline, "|-" a hole and "|+" another solid part. 1000 units to the em, baseline at y = 0,
# small letters are 540 high and capitals 740. Every corner is cut at 45 degrees, the angle of the tick in the logo.
# U+2611 is the ticked "o" of the name: write the logo as allD + U+2611 + ne.
# Lines starting with "mark" are accents, centred on x = 0. Accented letters are put together from them.
$letters = @"
U+0020 200
A 560 | 0,0 0,580 160,740 400,740 560,580 560,0 420,0 420,230 140,230 140,0 |- 140,360 420,360 420,530 350,600 210,600 140,530
B 560 | 0,0 0,740 420,740 540,620 540,450 470,375 560,285 560,120 440,0 |- 140,440 365,440 400,475 400,575 365,610 140,610 |- 140,130 385,130 420,165 420,275 385,310 140,310
C 540 | 160,0 0,160 0,580 160,740 400,740 540,600 540,480 400,480 400,540 340,600 205,600 140,535 140,205 205,140 340,140 400,200 400,260 540,260 540,140 400,0
D 560 | 0,0 0,740 400,740 560,580 560,160 400,0 |- 145,140 345,140 415,210 415,530 345,600 145,600
E 510 | 0,0 0,740 450,740 510,680 510,610 140,610 140,440 430,440 430,310 140,310 140,130 510,130 510,60 450,0
F 510 | 0,0 0,740 450,740 510,680 510,610 140,610 140,420 430,420 430,290 140,290 140,0
G 550 | 160,0 0,160 0,580 160,740 400,740 550,590 550,500 410,500 410,535 345,600 205,600 140,535 140,205 205,140 410,140 410,270 290,270 290,400 550,400 550,0
H 560 | 0,0 0,740 140,740 140,440 420,440 420,740 560,740 560,0 420,0 420,300 140,300 140,0
I 140 | 0,0 0,740 140,740 140,0
J 460 | 130,0 0,130 0,230 140,230 140,190 190,140 270,140 320,190 320,740 460,740 460,130 330,0
K 530 | 0,0 0,740 140,740 140,450 220,450 370,600 370,740 510,740 510,545 345,380 530,195 530,0 390,0 390,140 215,310 140,310 140,0
L 480 | 0,0 0,740 140,740 140,140 480,140 480,60 420,0
M 680 | 0,0 0,740 140,740 340,540 540,740 680,740 680,0 540,0 540,550 340,350 140,550 140,0
N 570 | 0,0 0,740 140,740 430,420 430,740 570,740 570,0 430,0 430,210 140,530 140,0
O 560 | 160,0 0,160 0,580 160,740 400,740 560,580 560,160 400,0 |- 205,140 355,140 420,205 420,535 355,600 205,600 140,535 140,205
P 550 | 0,0 0,740 400,740 550,590 550,390 400,240 140,240 140,0 |- 140,370 345,370 410,435 410,545 345,610 140,610
Q 600 | 160,0 0,160 0,580 160,740 400,740 560,580 560,160 400,0 |- 205,140 355,140 420,205 420,535 355,600 205,600 140,535 140,205 |+ 310,180 410,280 620,70 620,-80 570,-80
R 560 | 0,0 0,740 400,740 550,590 550,390 460,300 560,200 560,0 420,0 420,145 325,240 140,240 140,0 |- 140,370 345,370 410,435 410,545 345,610 140,610
S 530 | 60,0 0,60 0,130 340,130 390,180 390,255 335,310 130,310 0,440 0,610 130,740 450,740 510,680 510,610 190,610 140,560 140,490 190,440 400,440 530,310 530,130 400,0
T 540 | 200,0 200,600 0,600 0,680 60,740 480,740 540,680 540,600 340,600 340,0
U 560 | 150,0 0,150 0,740 140,740 140,205 205,140 355,140 420,205 420,740 560,740 560,150 410,0
V 560 | 230,0 0,300 0,740 140,740 140,350 280,165 420,350 420,740 560,740 560,300 330,0
W 760 | 130,0 0,130 0,740 140,740 140,200 200,140 250,140 310,200 310,560 450,560 450,200 510,140 560,140 620,200 620,740 760,740 760,130 630,0 470,0 380,90 290,0
X 560 | 0,0 0,170 200,370 0,570 0,740 140,740 140,630 280,490 420,630 420,740 560,740 560,570 360,370 560,170 560,0 420,0 420,110 280,250 140,110 140,0
Y 560 | 210,0 210,280 0,490 0,740 140,740 140,550 280,410 420,550 420,740 560,740 560,490 350,280 350,0
Z 520 | 0,0 0,180 350,600 0,600 0,680 60,740 520,740 520,570 170,140 520,140 520,60 460,0
a 500 | 40,540 380,540 500,420 500,0 110,0 0,110 0,220 100,320 360,320 360,390 320,430 40,430 |- 160,110 360,110 360,215 160,215 140,195 140,130
b 500 | 0,0 0,740 140,740 140,540 370,540 500,410 500,130 370,0 |- 140,130 315,130 360,175 360,365 315,410 140,410
c 470 | 130,0 0,130 0,410 130,540 400,540 470,470 470,410 185,410 140,365 140,175 185,130 470,130 470,70 400,0
d 500 | 130,0 0,130 0,410 130,540 360,540 360,740 500,740 500,0 |- 185,130 360,130 360,410 185,410 140,365 140,175
e 500 | 130,0 0,130 0,410 130,540 370,540 500,410 500,215 140,215 140,160 185,115 470,115 470,60 410,0 |- 140,320 360,320 360,385 315,430 185,430 140,385
f 360 | 80,0 80,415 0,415 0,540 80,540 80,620 200,740 360,740 360,615 260,615 220,575 220,540 350,540 350,415 220,415 220,0
g 500 | 130,0 0,130 0,410 130,540 500,540 500,-70 380,-190 60,-190 60,-70 320,-70 360,-30 360,0 |- 185,130 360,130 360,410 185,410 140,365 140,175
h 500 | 0,0 0,740 140,740 140,540 370,540 500,410 500,0 360,0 360,365 315,410 140,410 140,0
i 140 | 0,0 0,540 140,540 140,0 |+ 0,620 0,760 75,760 140,695 140,620
U+0131 140 | 0,0 0,540 140,540 140,0
j 220 | 0,-190 0,-70 40,-70 80,-30 80,540 220,540 220,-70 100,-190 |+ 80,620 80,760 155,760 220,695 220,620
k 500 | 0,0 0,740 140,740 140,345 190,345 340,495 340,540 490,540 490,445 320,275 500,95 500,0 360,0 360,45 190,215 140,215 140,0
l 140 | 0,0 0,740 75,740 140,675 140,0
m 760 | 0,0 0,540 640,540 760,420 760,0 620,0 620,375 585,410 450,410 450,0 310,0 310,410 140,410 140,0
n 500 | 0,0 0,540 370,540 500,410 500,0 360,0 360,360 315,405 140,405 140,0
o 500 | 130,0 0,130 0,410 130,540 370,540 500,410 500,130 370,0 |- 185,130 315,130 360,175 360,365 315,410 185,410 140,365 140,175
p 500 | 0,-190 0,540 370,540 500,410 500,130 370,0 140,0 140,-190 |- 140,130 315,130 360,175 360,365 315,410 140,410
q 500 | 130,0 0,130 0,410 130,540 500,540 500,-190 360,-190 360,0 |- 185,130 360,130 360,410 185,410 140,365 140,175
r 350 | 0,0 0,540 290,540 350,480 350,410 190,410 140,360 140,0
s 470 | 50,0 0,50 0,110 290,110 330,150 330,180 295,215 110,215 0,325 0,430 110,540 410,540 460,490 460,430 175,430 140,395 140,360 175,325 360,325 470,215 470,110 360,0
t 360 | 200,0 80,120 80,415 0,415 0,540 80,540 80,680 220,680 220,540 360,540 360,415 220,415 220,165 255,130 360,130 360,0
u 500 | 130,0 0,130 0,540 140,540 140,175 185,130 360,130 360,540 500,540 500,0
v 500 | 200,0 0,230 0,540 140,540 140,285 250,155 360,285 360,540 500,540 500,230 300,0
w 720 | 120,0 0,120 0,540 140,540 140,165 175,130 255,130 290,165 290,420 430,420 430,165 465,130 545,130 580,165 580,540 720,540 720,120 600,0 440,0 360,80 280,0
x 500 | 0,0 0,110 160,270 0,430 0,540 140,540 140,485 250,375 360,485 360,540 500,540 500,430 340,270 500,110 500,0 360,0 360,55 250,165 140,55 140,0
y 500 | 60,-190 60,-70 320,-70 360,-30 360,0 130,0 0,130 0,540 140,540 140,175 185,130 360,130 360,540 500,540 500,-70 380,-190
z 460 | 0,0 0,140 270,410 0,410 0,480 60,540 460,540 460,400 190,130 460,130 460,60 400,0
0 520 | 150,0 0,150 0,590 150,740 370,740 520,590 520,150 370,0 |- 205,135 315,135 380,200 380,540 315,605 205,605 140,540 140,200
1 520 | 60,0 60,130 200,130 200,560 60,560 60,640 160,740 340,740 340,130 470,130 470,0
2 520 | 0,0 0,190 380,520 380,560 335,605 140,605 140,520 0,520 0,610 130,740 390,740 520,610 520,460 160,135 520,135 520,60 460,0
3 520 | 60,0 0,60 0,130 340,130 380,170 380,270 340,310 120,310 120,435 320,435 365,480 365,570 330,610 0,610 0,680 60,740 385,740 505,620 505,450 430,375 520,285 520,130 390,0
4 520 | 320,0 320,150 0,150 0,320 250,740 400,740 130,280 320,280 320,450 460,450 460,280 520,280 520,150 460,150 460,0
5 520 | 60,0 0,60 0,130 330,130 380,180 380,290 330,340 0,340 0,740 440,740 500,680 500,610 140,610 140,470 390,470 520,340 520,130 390,0
6 520 | 150,0 0,150 0,590 150,740 420,740 480,680 480,610 205,610 140,545 140,450 390,450 520,320 520,130 390,0 |- 190,125 335,125 380,170 380,280 335,325 140,325 140,175
7 520 | 100,0 360,605 0,605 0,680 60,740 520,740 520,600 250,0
8 520 | 130,0 0,130 0,290 80,375 20,440 20,620 140,740 380,740 500,620 500,440 440,375 520,290 520,130 390,0 |- 190,125 330,125 380,175 380,265 330,315 190,315 140,265 140,175 |- 200,435 320,435 360,475 360,575 320,615 200,615 160,575 160,475
9 520 | 370,740 520,590 520,150 370,0 100,0 40,60 40,130 315,130 380,195 380,290 130,290 0,420 0,610 130,740 |- 330,615 185,615 140,570 140,460 185,415 380,415 380,565
. 140 | 0,0 0,140 140,140 140,0
, 140 | 0,-110 0,140 140,140 140,0 30,-110
: 140 | 0,0 0,140 140,140 140,0 |+ 0,400 0,540 140,540 140,400
; 140 | 0,-110 0,140 140,140 140,0 30,-110 |+ 0,400 0,540 140,540 140,400
! 140 | 0,220 0,740 140,740 140,220 |+ 0,0 0,140 140,140 140,0
? 460 | 150,220 150,330 320,470 320,565 285,605 0,605 0,680 60,740 340,740 460,620 460,420 290,280 290,220 |+ 150,0 150,140 290,140 290,0
' 120 | 0,500 0,740 120,740 120,500
" 300 | 0,500 0,740 120,740 120,500 |+ 180,500 180,740 300,740 300,500
U+2018 120 | 0,480 0,650 90,740 120,740 120,480
U+2019 120 | 0,480 0,740 120,740 120,570 30,480
U+201C 300 | 0,480 0,650 90,740 120,740 120,480 |+ 180,480 180,650 270,740 300,740 300,480
U+201D 300 | 0,480 0,740 120,740 120,570 30,480 |+ 180,480 180,740 300,740 300,570 210,480
- 320 | 0,250 0,380 320,380 320,250
U+2013 440 | 0,250 0,380 440,380 440,250
U+2014 680 | 0,250 0,380 680,380 680,250
_ 480 | 0,-130 0,0 480,0 480,-130
/ 410 | 0,-60 270,800 410,800 140,-60
\ 410 | 270,-60 0,800 140,800 410,-60
| 130 | 0,-120 0,820 130,820 130,-120
( 220 | 120,-100 0,20 0,700 120,820 220,820 220,710 140,630 140,90 220,10 220,-100
) 220 | 0,-100 0,10 80,90 80,630 0,710 0,820 100,820 220,700 220,20 100,-100
[ 230 | 0,-100 0,820 230,820 230,700 140,700 140,20 230,20 230,-100
] 230 | 0,-100 0,20 90,20 90,700 0,700 0,820 230,820 230,-100
& 580 | 130,0 0,130 0,290 80,375 20,440 20,620 140,740 390,740 450,680 450,610 200,610 160,570 160,475 200,435 360,435 360,540 500,540 500,435 580,435 580,310 500,310 500,0 |- 190,130 360,130 360,310 190,310 140,260 140,180
% 640 | 40,400 0,440 0,700 40,740 240,740 280,700 280,440 240,400 |- 100,490 180,490 180,650 100,650 |+ 400,0 360,40 360,300 400,340 600,340 640,300 640,40 600,0 |- 460,90 540,90 540,250 460,250 |+ 100,0 420,740 540,740 220,0
+ 440 | 155,100 155,250 0,250 0,380 155,380 155,530 285,530 285,380 440,380 440,250 285,250 285,100
= 440 | 0,130 0,260 440,260 440,130 |+ 0,370 0,500 440,500 440,370
U+00B7 140 | 0,240 0,380 140,380 140,240
U+2022 200 | 50,210 0,260 0,360 50,410 150,410 200,360 200,260 150,210
U+2026 540 | 0,0 0,140 140,140 140,0 |+ 200,0 200,140 340,140 340,0 |+ 400,0 400,140 540,140 540,0
U+00B0 280 | 70,440 0,510 0,670 70,740 210,740 280,670 280,510 210,440 |- 100,530 180,530 180,650 100,650
U+2122 600 | 90,440 90,660 0,660 0,740 260,740 260,660 170,660 170,440 |+ 310,440 310,740 380,740 455,665 530,740 600,740 600,440 520,440 520,630 455,565 390,630 390,440
U+00D8 560 | 160,0 0,160 0,580 160,740 400,740 560,580 560,160 400,0 |- 205,140 355,140 420,205 420,535 355,600 205,600 140,535 140,205 |+ 140,200 140,330 420,540 420,410
U+00F8 500 | 130,0 0,130 0,410 130,540 370,540 500,410 500,130 370,0 |- 185,130 315,130 360,175 360,365 315,410 185,410 140,365 140,175 |+ 140,170 140,270 360,370 360,270
U+2611 560 | 90,0 0,90 0,450 90,540 470,540 560,450 560,90 470,0 |- 230,115 470,355 400,425 230,255 160,325 90,255
mark 0300 | 60,600 -20,760 -140,760 -50,600
mark 0301 | -60,600 20,760 140,760 50,600
mark 0302 | -160,600 -60,760 60,760 160,600 50,600 0,680 -50,600
mark 030C | -160,760 -50,760 0,680 50,760 160,760 60,600 -60,600
mark 0308 | -150,620 -150,750 -25,750 -25,620 |+ 25,620 25,750 150,750 150,620
mark 0307 | -65,620 -65,750 65,750 65,620
mark 0303 | -170,610 -170,690 -110,750 -20,750 50,690 80,690 80,750 170,750 170,670 110,610 20,610 -50,670 -80,670 -80,610
mark 0304 | -150,630 -150,730 150,730 150,630
mark 030A | -60,590 -120,650 -120,730 -60,790 60,790 120,730 120,650 60,590 |- -30,660 30,660 30,720 -30,720
mark 0327 | -50,0 -50,-70 40,-70 40,-110 -80,-110 -80,-190 90,-190 140,-140 140,-40 100,0
"@
$side = 40 # space on each side of a letter

Add-Type -TypeDefinition @'
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Text;
public class AllDoneFont {
    class Out : MemoryStream {
        public Out U16(params int[] v) { foreach (int x in v) { WriteByte((byte)(x >> 8)); WriteByte((byte)x); } return this; }
        public Out U32(params long[] v) { foreach (long x in v) U16((int)((x >> 16) & 0xFFFF), (int)(x & 0xFFFF)); return this; }
    }
    static uint Sum(byte[] b) { uint s = 0; for (int i = 0; i < b.Length; i += 4) for (int k = 0; k < 4; k++) s += (uint)(i + k < b.Length ? b[i + k] : 0) << (24 - 8 * k); return s; }
    static int[][] Points(string t) { return t.Split(' ').Select(p => p.Split(',').Select(int.Parse).ToArray()).ToArray(); }
    static long Area(int[][] p) { long a = 0; for (int i = 0; i < p.Length; i++) { var q = p[(i + 1) % p.Length]; a += (long)p[i][0] * q[1] - (long)q[0] * p[i][1]; } return a; }

    readonly SortedDictionary<int, KeyValuePair<int, string[]>> glyphs = new SortedDictionary<int, KeyValuePair<int, string[]>>();
    readonly Dictionary<char, string[]> marks = new Dictionary<char, string[]>();
    // outlines keep their sign: "-" for a hole, "+" for a solid part
    public void Read(string line) {
        bool bar = line.StartsWith("| ");
        string[] parts = (bar ? "U+007C" + line.Substring(1) : line).Split('|');
        string[] head = parts[0].Trim().Split(' ');
        string[] outlines = parts.Skip(1).Select(p => (p[0] == '-' ? "-" : "+") + p.TrimStart('-', '+').Trim()).ToArray();
        if (head[0] == "mark") { marks[(char)Convert.ToInt32(head[1], 16)] = outlines; return; }
        int code = head[0].Length > 2 ? Convert.ToInt32(head[0].Substring(2), 16) : head[0][0];
        glyphs[code] = new KeyValuePair<int, string[]>(int.Parse(head[1]), outlines);
    }
    static string Move(string outline, int x, int y) { return outline[0] + string.Join(" ", Points(outline.Substring(1)).Select(p => (p[0] + x) + "," + (p[1] + y))); }
    /// Accented letters, and pairs that share a stem.
    public void Compose() {
        for (int code = 0xC0; code < 0x180; code++) {
            string parts = ((char)code).ToString().Normalize(NormalizationForm.FormD);
            if (parts.Length != 2 || !marks.ContainsKey(parts[1]) || glyphs.ContainsKey(code)) continue;
            bool capital = char.IsUpper(parts[0]);
            if (!capital && "aceinorsuyz".IndexOf(parts[0]) < 0) continue;
            var letter = glyphs[parts[0] == 'i' ? 0x131 : parts[0]];
            int up = capital && parts[1] != '\u0327' ? 200 : 0;
            // a thin letter is as wide as its accent, so neighbours never touch it
            int width = Math.Max(letter.Key, 2 * marks[parts[1]].SelectMany(m => Points(m.Substring(1))).Max(p => Math.Abs(p[0])));
            glyphs[code] = new KeyValuePair<int, string[]>(width, letter.Value.Select(o => Move(o, (width - letter.Key) / 2, 0)).Concat(marks[parts[1]].Select(m => Move(m, width / 2, up))).ToArray());
        }
        foreach (var pair in new[] { "\u0152OE420", "\u0153oe360", "\u00C6AE420", "\u00E6ae360" }) {
            int shift = int.Parse(pair.Substring(3));
            glyphs[pair[0]] = new KeyValuePair<int, string[]>(glyphs[pair[2]].Key + shift, glyphs[pair[1]].Value.Concat(glyphs[pair[2]].Value.Select(o => Move(o, shift, 0))).ToArray());
        }
    }

    public void Save(string file, int side, string family, int UP, int DOWN) {
        var all = new List<KeyValuePair<int, string[]>> { new KeyValuePair<int, string[]>(400, new[] { "+0,0 0,740 400,740 400,0", "-80,80 320,80 320,660 80,660" }) };
        all.AddRange(glyphs.Values);
        int[] codes = glyphs.Keys.ToArray();
        Out glyf = new Out(), loca = new Out(), hmtx = new Out();
        int most = 0, rings = 0, wide = 0, left = 0, low = 0, right = 0, high = 0;
        foreach (var g in all) {
            loca.U32(glyf.Length);
            wide = Math.Max(wide, g.Key + 2 * side);
            hmtx.U16(g.Key + 2 * side, g.Value.Length > 0 ? side : 0);
            if (g.Value.Length == 0) continue;
            // bodies run clockwise and holes the other way, as TrueType wants
            var outlines = g.Value.Select((t, i) => { var p = Points(t.Substring(1)); return (Area(p) < 0) == (t[0] == '+') ? p : p.Reverse().ToArray(); }).ToArray();
            var flat = outlines.SelectMany(p => p).Select(p => new[] { p[0] + side, p[1] }).ToArray();
            most = Math.Max(most, flat.Length); rings = Math.Max(rings, outlines.Length);
            left = Math.Min(left, flat.Min(p => p[0])); low = Math.Min(low, flat.Min(p => p[1])); right = Math.Max(right, flat.Max(p => p[0])); high = Math.Max(high, flat.Max(p => p[1]));
            glyf.U16(outlines.Length, flat.Min(p => p[0]), flat.Min(p => p[1]), flat.Max(p => p[0]), flat.Max(p => p[1]));
            int end = -1;
            foreach (var p in outlines) { end += p.Length; glyf.U16(end); }
            glyf.U16(0);
            foreach (var p in flat) glyf.WriteByte(1);
            for (int axis = 0; axis < 2; axis++) { int at = 0; foreach (var p in flat) { glyf.U16(p[axis] - at); at = p[axis]; } }
            while (glyf.Length % 4 != 0) glyf.WriteByte(0);
        }
        loca.U32(glyf.Length);

        int n = codes.Length + 1, pow = 1, log = 0;
        while (pow * 2 <= n) { pow *= 2; log++; }
        var cmap = new Out().U16(0, 1, 3, 1).U32(12).U16(4, 16 + 8 * n, 0, 2 * n, 2 * pow, log, 2 * (n - pow));
        foreach (int c in codes) cmap.U16(c);
        cmap.U16(0xFFFF, 0);
        foreach (int c in codes) cmap.U16(c);
        cmap.U16(0xFFFF);
        for (int i = 0; i < codes.Length; i++) cmap.U16(i + 1 - codes[i]);
        cmap.U16(1);
        for (int i = 0; i < n; i++) cmap.U16(0);

        string[] names = { family, "Regular", family + " 1.0", family, "Version 1.0", family.Replace(" ", "") + "-Regular" };
        Out name = new Out().U16(0, names.Length, 6 + 12 * names.Length), text = new Out();
        for (int i = 0; i < names.Length; i++) { byte[] b = Encoding.BigEndianUnicode.GetBytes(names[i]); name.U16(3, 1, 0x409, i + 1, b.Length, (int)text.Length); text.Write(b, 0, b.Length); }
        text.WriteTo(name);

        var tables = new SortedDictionary<string, byte[]>(StringComparer.Ordinal);
        tables["OS/2"] = new Out().U16(4, 580, 700, 5, 0, 650, 600, 0, 75, 650, 600, 0, 350, 50, 300, 0).U16(0, 0, 0, 0, 0).U32(1, 0, 0, 0).U32(0x4F444353)
            .U16(0x40, codes.First(), codes.Last(), UP, -DOWN, 0, UP, DOWN).U32(1, 0).U16(540, 740, 0, 32, 1).ToArray();
        tables["cmap"] = cmap.ToArray(); tables["glyf"] = glyf.ToArray(); tables["loca"] = loca.ToArray(); tables["hmtx"] = hmtx.ToArray(); tables["name"] = name.ToArray();
        tables["head"] = new Out().U32(0x00010000, 0x00010000, 0, 0x5F0F3CF5).U16(3, 1000).U32(0, 3849984000, 0, 3849984000).U16(left, low, right, high, 0, 8, 2, 1, 0).ToArray();
        tables["hhea"] = new Out().U32(0x00010000).U16(UP, -DOWN, 0, wide, 0, 0, wide - side, 1, 0, 0, 0, 0, 0, 0, 0, all.Count).ToArray();
        tables["maxp"] = new Out().U32(0x00010000).U16(all.Count, most, rings, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0).ToArray();
        tables["post"] = new Out().U32(0x00030000, 0).U16(-100, 50).U32(0, 0, 0, 0, 0).ToArray();

        int count = tables.Count; pow = 1; log = 0;
        while (pow * 2 <= count) { pow *= 2; log++; }
        Out head = new Out().U32(0x00010000).U16(count, 16 * pow, log, 16 * (count - pow)), body = new Out();
        int start = 12 + 16 * count, headAt = 0;
        foreach (var t in tables) {
            if (t.Key == "head") headAt = start + (int)body.Length;
            byte[] tag = Encoding.ASCII.GetBytes(t.Key); head.Write(tag, 0, 4);
            head.U32(Sum(t.Value), start + body.Length, t.Value.Length);
            body.Write(t.Value, 0, t.Value.Length);
            while (body.Length % 4 != 0) body.WriteByte(0);
        }
        body.WriteTo(head);
        byte[] font = head.ToArray();
        uint fix = 0xB1B0AFBA - Sum(font);
        for (int k = 0; k < 4; k++) font[headAt + 8 + k] = (byte)(fix >> (24 - 8 * k));
        File.WriteAllBytes(file, font);
    }
}
'@
$font = New-Object AllDoneFont
$letters -split "`r?`n" | Where-Object { $_ } | ForEach-Object { $font.Read($_) }
$font.Compose()
$font.Save((Join-Path $PSScriptRoot 'allDone.ttf'), $side, 'allDone', 960, 200)

# The pixel font. pixel-font.txt has one character per line: character (or U+code), then its rows from top to bottom,
# "#" for a pixel and "_" for none. Capitals fill the 7 rows above the baseline. "@2" starts two rows lower, where small
# letters do; rows 8 and 9 hang below. One pixel is a tenth of the font size, so sizes 20, 30, 40 are perfectly sharp.
function Get-Outline([string[]]$rows, [int]$first, [int]$left) {
    for ($y = 0; $y -lt $rows.Count; $y++) {
        foreach ($run in [regex]::Matches($rows[$y], '#+')) {
            $x0 = 100 * ($left + $run.Index); $x1 = $x0 + 100 * $run.Length; $low = 100 * (6 - $first - $y); $high = $low + 100
            "| $x0,$low $x0,$high $x1,$high $x1,$low"
        }
    }
}
$font = New-Object AllDoneFont
$drawn = New-Object 'Collections.Generic.Dictionary[string,object]' # letters differ by case
foreach ($line in (Get-Content (Join-Path $PSScriptRoot 'pixel-font.txt') | Where-Object { $_ })) {
    $part = $line.Split(' ')
    $first = if ($part[1][0] -eq '@') { [int]$part[1].Substring(1) } else { 0 }
    $rows = $part[-1].Split(',')
    $key = if ($part[0] -match '^U\+') { [string][char][Convert]::ToInt32($part[0].Substring(2), 16) } else { $part[0] }
    $drawn[$key] = @{ rows = $rows; first = $first; wide = ($rows | Measure-Object Length -Maximum).Maximum }
}
foreach ($key in @($drawn.Keys)) {
    if ($key.Length -gt 1) { continue }
    $g = $drawn[$key]
    $font.Read(('U+{0:X4} {1} {2}' -f [int][char]$key, (100 * $g.wide + 100), ((Get-Outline $g.rows $g.first 0) -join ' ')).Trim())
}
foreach ($code in 0xC0..0x17F) {
    $two = ([string][char]$code).Normalize([Text.NormalizationForm]::FormD)
    if ($two.Length -ne 2) { continue }
    $mark = 'mark{0:X4}' -f [int]$two[1]
    if (-not $drawn.ContainsKey($mark) -or -not $drawn.ContainsKey([string]$two[0])) { continue }
    $g = if ($two[0] -ceq 'i') { $drawn[[string][char]0x131] } else { $drawn[[string]$two[0]] }
    $m = $drawn[$mark]
    $wide = [Math]::Max($g.wide, $m.wide)
    # accents stand right above the letter, the cedilla hangs below it
    $first = if ($two[1] -eq [char]0x327) { 7 } elseif ($g.first -gt 0) { -1 } else { -3 }
    $all = @(Get-Outline $g.rows $g.first ([Math]::Floor(($wide - $g.wide) / 2))) + @(Get-Outline $m.rows $first ([Math]::Floor(($wide - $m.wide) / 2)))
    $font.Read(('U+{0:X4} {1} {2}' -f $code, (100 * $wide + 100), ($all -join ' ')))
}
$font.Save((Join-Path $PSScriptRoot 'pixel.ttf'), 0, 'allDone Pixel', 800, 200)