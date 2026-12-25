// Zeigt Bilder über die Grafikkarte. Das Bild liegt dort einmal mit seinen linearen Werten; Entwickeln heißt nur, eine
// neue Tafel aus dem Kern hineinzulegen. So folgt die Ansicht jedem Regler und zeigt dasselbe wie der Export.

import type { Ausrichtung } from "../vertrag/Ausrichtung";

/** Einträge der Tafel, wie im Kern (`TAFEL`) */
const TAFEL = 4096;
const MERKEN = 3;

const ECKEN = `#version 300 es
void main() { gl_Position = vec4(vec2((gl_VertexID << 1) & 2, gl_VertexID & 2) * 2.0 - 1.0, 0.0, 1.0); }`;

const PIXEL = `#version 300 es
precision highp float;
precision highp sampler2D;
uniform sampler2D bild;
uniform sampler2D tafel;
uniform vec2 mitte;
uniform vec2 groesse;
uniform float schirm;
uniform int viertel;
uniform bool gespiegelt;
uniform bool marken;
uniform float farbe;
out vec4 aus;

float an(float wert, int kanal) {
  float s = pow(clamp(wert, 0.0, 1.0), 0.25) * ${(TAFEL - 1).toFixed(1)};
  int i = min(int(s), ${TAFEL - 2});
  return mix(texelFetch(tafel, ivec2(i, 0), 0)[kanal], texelFetch(tafel, ivec2(i + 1, 0), 0)[kanal], s - float(i));
}

void main() {
  vec2 p = (vec2(gl_FragCoord.x, schirm - gl_FragCoord.y) - mitte) / groesse + 0.5;
  // Erst zurückspiegeln, dann zurückdrehen: umgekehrt wie beim Ausrichten
  if (gespiegelt) p.x = 1.0 - p.x;
  vec2 q = viertel == 0 ? p : viertel == 1 ? vec2(p.y, 1.0 - p.x) : viertel == 2 ? 1.0 - p : vec2(1.0 - p.y, p.x);
  vec3 roh = texture(bild, q).rgb;
  if (any(lessThan(p, vec2(0.0))) || any(greaterThan(p, vec2(1.0)))) { aus = vec4(0.0, 0.0, 0.0, 1.0); return; }
  vec3 f = vec3(an(roh.r, 0), an(roh.g, 1), an(roh.b, 2));
  float licht = dot(f, vec3(0.2126, 0.7152, 0.0722));
  f = clamp(licht + (f - licht) * farbe, 0.0, 1.0);
  if (marken && max(f.r, max(f.g, f.b)) >= 254.5 / 255.0) f = vec3(1.0, 0.08, 0.08);
  aus = vec4(f, 1.0);
}`;

export interface Seite {
  /** Schlüssel des Bildes in der Grafikkarte */
  bild: string;
  /** Welche der beiden Tafeln gilt */
  tafel: 0 | 1;
  farbe: number;
}
export interface Lage {
  ausrichtung: Ausrichtung;
  /** Pixel des Schirms je Pixel des Bildes */
  massstab: number;
  x: number;
  y: number;
  marken: boolean;
}

export class Bildflaeche {
  readonly gl: WebGL2RenderingContext;
  private programm: WebGLProgram;
  private orte = new Map<string, WebGLUniformLocation | null>();
  private bilder = new Map<string, { textur: WebGLTexture; breite: number; hoehe: number }>();
  private tafeln: WebGLTexture[];

  constructor(private leinwand: HTMLCanvasElement) {
    const gl = leinwand.getContext("webgl2", { alpha: false, antialias: false });
    if (!gl) throw new Error("Die Grafikkarte kann dieses Bild nicht zeigen");
    this.gl = gl;
    // Ohne diese Erweiterung lassen sich keine verkleinerten Fassungen aus halben Gleitkommazahlen rechnen
    gl.getExtension("EXT_color_buffer_float");
    this.programm = this.bauen();
    gl.bindVertexArray(gl.createVertexArray());
    this.tafeln = [this.textur(), this.textur()];
    for (const t of this.tafeln) {
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, TAFEL, 1, 0, gl.RGBA, gl.FLOAT, null);
    }
  }

  private bauen(): WebGLProgram {
    const gl = this.gl;
    const programm = gl.createProgram();
    for (const [art, text] of [[gl.VERTEX_SHADER, ECKEN], [gl.FRAGMENT_SHADER, PIXEL]] as const) {
      const s = gl.createShader(art)!;
      gl.shaderSource(s, text);
      gl.compileShader(s);
      gl.attachShader(programm, s);
    }
    gl.linkProgram(programm);
    if (!gl.getProgramParameter(programm, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(programm) ?? "Shader");
    return programm;
  }

  private textur(): WebGLTexture {
    const t = this.gl.createTexture();
    this.gl.bindTexture(this.gl.TEXTURE_2D, t);
    this.gl.texParameteri(this.gl.TEXTURE_2D, this.gl.TEXTURE_WRAP_S, this.gl.CLAMP_TO_EDGE);
    this.gl.texParameteri(this.gl.TEXTURE_2D, this.gl.TEXTURE_WRAP_T, this.gl.CLAMP_TO_EDGE);
    return t;
  }

  private ort(name: string): WebGLUniformLocation | null {
    if (!this.orte.has(name)) this.orte.set(name, this.gl.getUniformLocation(this.programm, name));
    return this.orte.get(name)!;
  }

  hat = (bild: string) => this.bilder.has(bild);
  masse = (bild: string) => this.bilder.get(bild);

  bildLegen(bild: string, breite: number, hoehe: number, daten: ArrayBuffer): void {
    const gl = this.gl;
    this.vergessen(bild);
    // Das am längsten liegende weicht
    while (this.bilder.size >= MERKEN) this.vergessen(this.bilder.keys().next().value!);
    const textur = this.textur();
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, breite, hoehe, 0, gl.RGBA, gl.HALF_FLOAT, new Uint16Array(daten));
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.generateMipmap(gl.TEXTURE_2D);
    this.bilder.set(bild, { textur, breite, hoehe });
  }

  vergessen(bild: string): void {
    const da = this.bilder.get(bild);
    if (da) this.gl.deleteTexture(da.textur);
    this.bilder.delete(bild);
  }

  tafelLegen(platz: 0 | 1, werte: Float32Array): void {
    const gl = this.gl;
    gl.bindTexture(gl.TEXTURE_2D, this.tafeln[platz]!);
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, TAFEL, 1, gl.RGBA, gl.FLOAT, werte);
  }

  /** Zeichnet; mit `links` steht bis zum Anteil `teiler` der Breite das andere Bild. */
  zeichnen(rechts: Seite, lage: Lage, links: Seite | null = null, teiler = 0): void {
    const gl = this.gl;
    const { width, height } = this.leinwand;
    gl.viewport(0, 0, width, height);
    gl.useProgram(this.programm);
    const bezug = this.bilder.get(rechts.bild);
    gl.disable(gl.SCISSOR_TEST);
    gl.clearColor(0, 0, 0, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    if (!bezug) return;
    const quer = lage.ausrichtung.viertel % 2 === 1;
    const [b, h] = quer ? [bezug.hoehe, bezug.breite] : [bezug.breite, bezug.hoehe];
    gl.uniform2f(this.ort("mitte"), width / 2 + lage.x, height / 2 + lage.y);
    gl.uniform2f(this.ort("groesse"), b * lage.massstab, h * lage.massstab);
    gl.uniform1f(this.ort("schirm"), height);
    gl.uniform1i(this.ort("viertel"), lage.ausrichtung.viertel);
    gl.uniform1i(this.ort("gespiegelt"), lage.ausrichtung.gespiegelt ? 1 : 0);
    gl.uniform1i(this.ort("marken"), lage.marken ? 1 : 0);
    gl.uniform1i(this.ort("bild"), 0);
    gl.uniform1i(this.ort("tafel"), 1);
    const kante = links ? Math.round(width * teiler) : 0;
    gl.enable(gl.SCISSOR_TEST);
    gl.scissor(kante, 0, width - kante, height);
    this.seite(rechts, lage.massstab);
    if (links) {
      gl.scissor(0, 0, kante, height);
      this.seite(links, lage.massstab);
    }
    gl.disable(gl.SCISSOR_TEST);
  }

  private seite(s: Seite, massstab: number): void {
    const gl = this.gl;
    const bild = this.bilder.get(s.bild);
    if (!bild) return;
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, this.tafeln[s.tafel]!);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, bild.textur);
    // Stark vergrößert will man die einzelnen Pixel sehen
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, massstab > 6 ? gl.NEAREST : gl.LINEAR);
    gl.uniform1f(this.ort("farbe"), s.farbe);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
}
