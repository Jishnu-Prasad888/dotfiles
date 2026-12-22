#!/usr/bin/env node
// Built from https://github.com/Jishnu-Prasad888/Shipyard (src/permissions). Do not edit; run npm run build.
var __create = Object.create;
var __defProp = Object.defineProperty;
var __getOwnPropDesc = Object.getOwnPropertyDescriptor;
var __getOwnPropNames = Object.getOwnPropertyNames;
var __getProtoOf = Object.getPrototypeOf;
var __hasOwnProp = Object.prototype.hasOwnProperty;
var __commonJS = (cb, mod) => function __require() {
  return mod || (0, cb[__getOwnPropNames(cb)[0]])((mod = { exports: {} }).exports, mod), mod.exports;
};
var __copyProps = (to, from, except, desc) => {
  if (from && typeof from === "object" || typeof from === "function") {
    for (let key of __getOwnPropNames(from))
      if (!__hasOwnProp.call(to, key) && key !== except)
        __defProp(to, key, { get: () => from[key], enumerable: !(desc = __getOwnPropDesc(from, key)) || desc.enumerable });
  }
  return to;
};
var __toESM = (mod, isNodeMode, target) => (target = mod != null ? __create(__getProtoOf(mod)) : {}, __copyProps(
  // If the importer is in node compatibility mode or this is not an ESM
  // file that has been converted to a CommonJS file using a Babel-
  // compatible transform (i.e. "__esModule" has not been set), then set
  // "default" to the CommonJS "module.exports" for node compatibility.
  isNodeMode || !mod || !mod.__esModule ? __defProp(target, "default", { value: mod, enumerable: true }) : target,
  mod
));

// node_modules/lz-string/libs/lz-string.js
var require_lz_string = __commonJS({
  "node_modules/lz-string/libs/lz-string.js"(exports, module) {
    var LZString2 = (function() {
      var f = String.fromCharCode;
      var keyStrBase64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";
      var keyStrUriSafe = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+-$";
      var baseReverseDic = {};
      function getBaseValue(alphabet, character) {
        if (!baseReverseDic[alphabet]) {
          baseReverseDic[alphabet] = {};
          for (var i = 0; i < alphabet.length; i++) {
            baseReverseDic[alphabet][alphabet.charAt(i)] = i;
          }
        }
        return baseReverseDic[alphabet][character];
      }
      var LZString3 = {
        compressToBase64: function(input) {
          if (input == null) return "";
          var res = LZString3._compress(input, 6, function(a) {
            return keyStrBase64.charAt(a);
          });
          switch (res.length % 4) {
            // To produce valid Base64
            default:
            // When could this happen ?
            case 0:
              return res;
            case 1:
              return res + "===";
            case 2:
              return res + "==";
            case 3:
              return res + "=";
          }
        },
        decompressFromBase64: function(input) {
          if (input == null) return "";
          if (input == "") return null;
          return LZString3._decompress(input.length, 32, function(index) {
            return getBaseValue(keyStrBase64, input.charAt(index));
          });
        },
        compressToUTF16: function(input) {
          if (input == null) return "";
          return LZString3._compress(input, 15, function(a) {
            return f(a + 32);
          }) + " ";
        },
        decompressFromUTF16: function(compressed) {
          if (compressed == null) return "";
          if (compressed == "") return null;
          return LZString3._decompress(compressed.length, 16384, function(index) {
            return compressed.charCodeAt(index) - 32;
          });
        },
        //compress into uint8array (UCS-2 big endian format)
        compressToUint8Array: function(uncompressed) {
          var compressed = LZString3.compress(uncompressed);
          var buf = new Uint8Array(compressed.length * 2);
          for (var i = 0, TotalLen = compressed.length; i < TotalLen; i++) {
            var current_value = compressed.charCodeAt(i);
            buf[i * 2] = current_value >>> 8;
            buf[i * 2 + 1] = current_value % 256;
          }
          return buf;
        },
        //decompress from uint8array (UCS-2 big endian format)
        decompressFromUint8Array: function(compressed) {
          if (compressed === null || compressed === void 0) {
            return LZString3.decompress(compressed);
          } else {
            var buf = new Array(compressed.length / 2);
            for (var i = 0, TotalLen = buf.length; i < TotalLen; i++) {
              buf[i] = compressed[i * 2] * 256 + compressed[i * 2 + 1];
            }
            var result = [];
            buf.forEach(function(c) {
              result.push(f(c));
            });
            return LZString3.decompress(result.join(""));
          }
        },
        //compress into a string that is already URI encoded
        compressToEncodedURIComponent: function(input) {
          if (input == null) return "";
          return LZString3._compress(input, 6, function(a) {
            return keyStrUriSafe.charAt(a);
          });
        },
        //decompress from an output of compressToEncodedURIComponent
        decompressFromEncodedURIComponent: function(input) {
          if (input == null) return "";
          if (input == "") return null;
          input = input.replace(/ /g, "+");
          return LZString3._decompress(input.length, 32, function(index) {
            return getBaseValue(keyStrUriSafe, input.charAt(index));
          });
        },
        compress: function(uncompressed) {
          return LZString3._compress(uncompressed, 16, function(a) {
            return f(a);
          });
        },
        _compress: function(uncompressed, bitsPerChar, getCharFromInt) {
          if (uncompressed == null) return "";
          var i, value, context_dictionary = {}, context_dictionaryToCreate = {}, context_c = "", context_wc = "", context_w = "", context_enlargeIn = 2, context_dictSize = 3, context_numBits = 2, context_data = [], context_data_val = 0, context_data_position = 0, ii;
          for (ii = 0; ii < uncompressed.length; ii += 1) {
            context_c = uncompressed.charAt(ii);
            if (!Object.prototype.hasOwnProperty.call(context_dictionary, context_c)) {
              context_dictionary[context_c] = context_dictSize++;
              context_dictionaryToCreate[context_c] = true;
            }
            context_wc = context_w + context_c;
            if (Object.prototype.hasOwnProperty.call(context_dictionary, context_wc)) {
              context_w = context_wc;
            } else {
              if (Object.prototype.hasOwnProperty.call(context_dictionaryToCreate, context_w)) {
                if (context_w.charCodeAt(0) < 256) {
                  for (i = 0; i < context_numBits; i++) {
                    context_data_val = context_data_val << 1;
                    if (context_data_position == bitsPerChar - 1) {
                      context_data_position = 0;
                      context_data.push(getCharFromInt(context_data_val));
                      context_data_val = 0;
                    } else {
                      context_data_position++;
                    }
                  }
                  value = context_w.charCodeAt(0);
                  for (i = 0; i < 8; i++) {
                    context_data_val = context_data_val << 1 | value & 1;
                    if (context_data_position == bitsPerChar - 1) {
                      context_data_position = 0;
                      context_data.push(getCharFromInt(context_data_val));
                      context_data_val = 0;
                    } else {
                      context_data_position++;
                    }
                    value = value >> 1;
                  }
                } else {
                  value = 1;
                  for (i = 0; i < context_numBits; i++) {
                    context_data_val = context_data_val << 1 | value;
                    if (context_data_position == bitsPerChar - 1) {
                      context_data_position = 0;
                      context_data.push(getCharFromInt(context_data_val));
                      context_data_val = 0;
                    } else {
                      context_data_position++;
                    }
                    value = 0;
                  }
                  value = context_w.charCodeAt(0);
                  for (i = 0; i < 16; i++) {
                    context_data_val = context_data_val << 1 | value & 1;
                    if (context_data_position == bitsPerChar - 1) {
                      context_data_position = 0;
                      context_data.push(getCharFromInt(context_data_val));
                      context_data_val = 0;
                    } else {
                      context_data_position++;
                    }
                    value = value >> 1;
                  }
                }
                context_enlargeIn--;
                if (context_enlargeIn == 0) {
                  context_enlargeIn = Math.pow(2, context_numBits);
                  context_numBits++;
                }
                delete context_dictionaryToCreate[context_w];
              } else {
                value = context_dictionary[context_w];
                for (i = 0; i < context_numBits; i++) {
                  context_data_val = context_data_val << 1 | value & 1;
                  if (context_data_position == bitsPerChar - 1) {
                    context_data_position = 0;
                    context_data.push(getCharFromInt(context_data_val));
                    context_data_val = 0;
                  } else {
                    context_data_position++;
                  }
                  value = value >> 1;
                }
              }
              context_enlargeIn--;
              if (context_enlargeIn == 0) {
                context_enlargeIn = Math.pow(2, context_numBits);
                context_numBits++;
              }
              context_dictionary[context_wc] = context_dictSize++;
              context_w = String(context_c);
            }
          }
          if (context_w !== "") {
            if (Object.prototype.hasOwnProperty.call(context_dictionaryToCreate, context_w)) {
              if (context_w.charCodeAt(0) < 256) {
                for (i = 0; i < context_numBits; i++) {
                  context_data_val = context_data_val << 1;
                  if (context_data_position == bitsPerChar - 1) {
                    context_data_position = 0;
                    context_data.push(getCharFromInt(context_data_val));
                    context_data_val = 0;
                  } else {
                    context_data_position++;
                  }
                }
                value = context_w.charCodeAt(0);
                for (i = 0; i < 8; i++) {
                  context_data_val = context_data_val << 1 | value & 1;
                  if (context_data_position == bitsPerChar - 1) {
                    context_data_position = 0;
                    context_data.push(getCharFromInt(context_data_val));
                    context_data_val = 0;
                  } else {
                    context_data_position++;
                  }
                  value = value >> 1;
                }
              } else {
                value = 1;
                for (i = 0; i < context_numBits; i++) {
                  context_data_val = context_data_val << 1 | value;
                  if (context_data_position == bitsPerChar - 1) {
                    context_data_position = 0;
                    context_data.push(getCharFromInt(context_data_val));
                    context_data_val = 0;
                  } else {
                    context_data_position++;
                  }
                  value = 0;
                }
                value = context_w.charCodeAt(0);
                for (i = 0; i < 16; i++) {
                  context_data_val = context_data_val << 1 | value & 1;
                  if (context_data_position == bitsPerChar - 1) {
                    context_data_position = 0;
                    context_data.push(getCharFromInt(context_data_val));
                    context_data_val = 0;
                  } else {
                    context_data_position++;
                  }
                  value = value >> 1;
                }
              }
              context_enlargeIn--;
              if (context_enlargeIn == 0) {
                context_enlargeIn = Math.pow(2, context_numBits);
                context_numBits++;
              }
              delete context_dictionaryToCreate[context_w];
            } else {
              value = context_dictionary[context_w];
              for (i = 0; i < context_numBits; i++) {
                context_data_val = context_data_val << 1 | value & 1;
                if (context_data_position == bitsPerChar - 1) {
                  context_data_position = 0;
                  context_data.push(getCharFromInt(context_data_val));
                  context_data_val = 0;
                } else {
                  context_data_position++;
                }
                value = value >> 1;
              }
            }
            context_enlargeIn--;
            if (context_enlargeIn == 0) {
              context_enlargeIn = Math.pow(2, context_numBits);
              context_numBits++;
            }
          }
          value = 2;
          for (i = 0; i < context_numBits; i++) {
            context_data_val = context_data_val << 1 | value & 1;
            if (context_data_position == bitsPerChar - 1) {
              context_data_position = 0;
              context_data.push(getCharFromInt(context_data_val));
              context_data_val = 0;
            } else {
              context_data_position++;
            }
            value = value >> 1;
          }
          while (true) {
            context_data_val = context_data_val << 1;
            if (context_data_position == bitsPerChar - 1) {
              context_data.push(getCharFromInt(context_data_val));
              break;
            } else context_data_position++;
          }
          return context_data.join("");
        },
        decompress: function(compressed) {
          if (compressed == null) return "";
          if (compressed == "") return null;
          return LZString3._decompress(compressed.length, 32768, function(index) {
            return compressed.charCodeAt(index);
          });
        },
        _decompress: function(length, resetValue, getNextValue) {
          var dictionary = [], next, enlargeIn = 4, dictSize = 4, numBits = 3, entry = "", result = [], i, w, bits, resb, maxpower, power, c, data = { val: getNextValue(0), position: resetValue, index: 1 };
          for (i = 0; i < 3; i += 1) {
            dictionary[i] = i;
          }
          bits = 0;
          maxpower = Math.pow(2, 2);
          power = 1;
          while (power != maxpower) {
            resb = data.val & data.position;
            data.position >>= 1;
            if (data.position == 0) {
              data.position = resetValue;
              data.val = getNextValue(data.index++);
            }
            bits |= (resb > 0 ? 1 : 0) * power;
            power <<= 1;
          }
          switch (next = bits) {
            case 0:
              bits = 0;
              maxpower = Math.pow(2, 8);
              power = 1;
              while (power != maxpower) {
                resb = data.val & data.position;
                data.position >>= 1;
                if (data.position == 0) {
                  data.position = resetValue;
                  data.val = getNextValue(data.index++);
                }
                bits |= (resb > 0 ? 1 : 0) * power;
                power <<= 1;
              }
              c = f(bits);
              break;
            case 1:
              bits = 0;
              maxpower = Math.pow(2, 16);
              power = 1;
              while (power != maxpower) {
                resb = data.val & data.position;
                data.position >>= 1;
                if (data.position == 0) {
                  data.position = resetValue;
                  data.val = getNextValue(data.index++);
                }
                bits |= (resb > 0 ? 1 : 0) * power;
                power <<= 1;
              }
              c = f(bits);
              break;
            case 2:
              return "";
          }
          dictionary[3] = c;
          w = c;
          result.push(c);
          while (true) {
            if (data.index > length) {
              return "";
            }
            bits = 0;
            maxpower = Math.pow(2, numBits);
            power = 1;
            while (power != maxpower) {
              resb = data.val & data.position;
              data.position >>= 1;
              if (data.position == 0) {
                data.position = resetValue;
                data.val = getNextValue(data.index++);
              }
              bits |= (resb > 0 ? 1 : 0) * power;
              power <<= 1;
            }
            switch (c = bits) {
              case 0:
                bits = 0;
                maxpower = Math.pow(2, 8);
                power = 1;
                while (power != maxpower) {
                  resb = data.val & data.position;
                  data.position >>= 1;
                  if (data.position == 0) {
                    data.position = resetValue;
                    data.val = getNextValue(data.index++);
                  }
                  bits |= (resb > 0 ? 1 : 0) * power;
                  power <<= 1;
                }
                dictionary[dictSize++] = f(bits);
                c = dictSize - 1;
                enlargeIn--;
                break;
              case 1:
                bits = 0;
                maxpower = Math.pow(2, 16);
                power = 1;
                while (power != maxpower) {
                  resb = data.val & data.position;
                  data.position >>= 1;
                  if (data.position == 0) {
                    data.position = resetValue;
                    data.val = getNextValue(data.index++);
                  }
                  bits |= (resb > 0 ? 1 : 0) * power;
                  power <<= 1;
                }
                dictionary[dictSize++] = f(bits);
                c = dictSize - 1;
                enlargeIn--;
                break;
              case 2:
                return result.join("");
            }
            if (enlargeIn == 0) {
              enlargeIn = Math.pow(2, numBits);
              numBits++;
            }
            if (dictionary[c]) {
              entry = dictionary[c];
            } else {
              if (c === dictSize) {
                entry = w + w.charAt(0);
              } else {
                return null;
              }
            }
            result.push(entry);
            dictionary[dictSize++] = w + entry.charAt(0);
            enlargeIn--;
            w = entry;
            if (enlargeIn == 0) {
              enlargeIn = Math.pow(2, numBits);
              numBits++;
            }
          }
        }
      };
      return LZString3;
    })();
    if (typeof define === "function" && define.amd) {
      define(function() {
        return LZString2;
      });
    } else if (typeof module !== "undefined" && module != null) {
      module.exports = LZString2;
    } else if (typeof angular !== "undefined" && angular != null) {
      angular.module("LZString", []).factory("LZString", function() {
        return LZString2;
      });
    }
  }
});

// src/permissions/cli.ts
import { readFileSync, writeFileSync } from "fs";

// src/excalidraw/diagram.ts
var import_lz_string = __toESM(require_lz_string(), 1);

// src/excalidraw/icons.ts
var arc = (cx, cy, r, from, to, steps = 12) => Array.from({ length: steps + 1 }, (_, i) => {
  const a = (from + (to - from) * i / steps) * Math.PI / 180;
  return [round(cx + r * Math.cos(a)), round(cy + r * Math.sin(a))];
});
var round = (n) => Math.round(n * 10) / 10;
var polygon = (cx, cy, r, n, rot = 0) => Array.from({ length: n }, (_, i) => {
  const a = (rot + 360 / n * i) * Math.PI / 180;
  return [round(cx + r * Math.cos(a)), round(cy + r * Math.sin(a))];
});
var zigzag = (x0, x1, y, amp, peaks) => {
  const pts = [[x0, y]];
  const step = (x1 - x0) / (peaks * 2);
  for (let i = 1; i < peaks * 2; i++) pts.push([round(x0 + step * i), i % 2 ? y - amp : y + amp]);
  pts.push([x1, y]);
  return pts;
};
var vzigzag = (x, y0, y1, amp, peaks) => zigzag(y0, y1, x, amp, peaks).map(([a, b]) => [b, a]);
var gearPts = (cx, cy, r, teeth, depth) => {
  const pts = [];
  for (let i = 0; i < teeth; i++) {
    const a0 = 360 / teeth * i;
    const s = 360 / teeth;
    for (const [da, rr] of [
      [0, r - depth],
      [s * 0.2, r],
      [s * 0.5, r],
      [s * 0.7, r - depth]
    ]) {
      const a = (a0 + da) * Math.PI / 180;
      pts.push([round(cx + rr * Math.cos(a)), round(cy + rr * Math.sin(a))]);
    }
  }
  return pts;
};
var L = (...pts) => ({ t: "line", pts });
var R = (x, y, w, h, more = {}) => ({ t: "rect", x, y, w, h, ...more });
var E = (x, y, w, h, more = {}) => ({ t: "ellipse", x, y, w, h, ...more });
var T = (x, y, s, size = 16) => ({ t: "text", x, y, s, size });
var A = (...pts) => ({ t: "arrow", pts });
var leads = (a = 30, b = 70) => [L([0, 20], [a, 20]), L([b, 20], [100, 20])];
var electrical = [
  {
    id: "resistor",
    name: "Resistor",
    tags: "resistor ohm r",
    w: 100,
    h: 40,
    prims: [L([0, 20], [25, 20]), L(...zigzag(25, 75, 20, 10, 3)), L([75, 20], [100, 20])]
  },
  {
    id: "capacitor",
    name: "Capacitor",
    tags: "capacitor cap c",
    w: 100,
    h: 40,
    prims: [...leads(45, 55), L([45, 4], [45, 36]), L([55, 4], [55, 36])]
  },
  {
    id: "capacitor-polarized",
    name: "Electrolytic capacitor",
    tags: "capacitor polarized electrolytic",
    w: 100,
    h: 40,
    prims: [
      ...leads(45, 55),
      L([45, 4], [45, 36]),
      L(...arc(70, 20, 16, 140, 220, 8)),
      T(30, 0, "+", 14)
    ]
  },
  {
    id: "inductor",
    name: "Inductor",
    tags: "inductor coil l choke",
    w: 100,
    h: 40,
    prims: [
      L([0, 25], [20, 25]),
      L(...arc(27.5, 25, 7.5, 180, 360, 8)),
      L(...arc(42.5, 25, 7.5, 180, 360, 8)),
      L(...arc(57.5, 25, 7.5, 180, 360, 8)),
      L(...arc(72.5, 25, 7.5, 180, 360, 8)),
      L([80, 25], [100, 25])
    ]
  },
  {
    id: "diode",
    name: "Diode",
    tags: "diode rectifier d",
    w: 100,
    h: 40,
    prims: [
      ...leads(35, 65),
      {
        t: "line",
        pts: [
          [35, 6],
          [35, 34],
          [65, 20]
        ],
        closed: true,
        fill: true
      },
      L([65, 6], [65, 34])
    ]
  },
  {
    id: "zener",
    name: "Zener diode",
    tags: "zener diode regulator",
    w: 100,
    h: 40,
    prims: [
      ...leads(35, 65),
      {
        t: "line",
        pts: [
          [35, 6],
          [35, 34],
          [65, 20]
        ],
        closed: true
      },
      L([58, 2], [65, 6], [65, 34], [72, 38])
    ]
  },
  {
    id: "led",
    name: "LED",
    tags: "led light diode",
    w: 100,
    h: 50,
    prims: [
      L([0, 30], [35, 30]),
      L([65, 30], [100, 30]),
      {
        t: "line",
        pts: [
          [35, 16],
          [35, 44],
          [65, 30]
        ],
        closed: true,
        fill: true
      },
      L([65, 16], [65, 44]),
      A([52, 12], [62, 2]),
      A([60, 16], [70, 6])
    ]
  },
  {
    id: "npn",
    name: "NPN transistor",
    tags: "transistor bjt npn",
    w: 80,
    h: 100,
    prims: [
      E(10, 15, 70, 70),
      L([0, 50], [35, 50]),
      L([35, 30], [35, 70]),
      L([35, 42], [60, 20], [60, 0]),
      A([35, 58], [60, 80]),
      L([60, 80], [60, 100])
    ]
  },
  {
    id: "pnp",
    name: "PNP transistor",
    tags: "transistor bjt pnp",
    w: 80,
    h: 100,
    prims: [
      E(10, 15, 70, 70),
      L([0, 50], [35, 50]),
      L([35, 30], [35, 70]),
      A([60, 20], [37, 40]),
      L([60, 20], [60, 0]),
      L([35, 58], [60, 80], [60, 100])
    ]
  },
  {
    id: "mosfet",
    name: "N-channel MOSFET",
    tags: "mosfet fet transistor nmos",
    w: 80,
    h: 100,
    prims: [
      L([0, 60], [28, 60]),
      L([28, 30], [28, 70]),
      L([36, 26], [36, 38]),
      L([36, 44], [36, 56]),
      L([36, 62], [36, 74]),
      L([36, 32], [60, 32], [60, 0]),
      L([36, 68], [60, 68], [60, 100]),
      A([60, 50], [38, 50]),
      L([60, 50], [60, 68])
    ]
  },
  {
    id: "opamp",
    name: "Op-amp",
    tags: "opamp amplifier comparator",
    w: 100,
    h: 90,
    prims: [
      {
        t: "line",
        pts: [
          [20, 5],
          [20, 85],
          [85, 45]
        ],
        closed: true
      },
      L([0, 25], [20, 25]),
      L([0, 65], [20, 65]),
      L([85, 45], [100, 45]),
      T(25, 14, "\u2212", 16),
      T(25, 54, "+", 16)
    ]
  },
  {
    id: "ground",
    name: "Ground",
    tags: "ground gnd earth",
    w: 60,
    h: 50,
    prims: [
      L([30, 0], [30, 22]),
      L([8, 22], [52, 22]),
      L([16, 32], [44, 32]),
      L([24, 42], [36, 42])
    ]
  },
  {
    id: "vcc",
    name: "Supply rail",
    tags: "vcc vdd supply power rail",
    w: 60,
    h: 50,
    prims: [L([30, 50], [30, 18]), L([10, 18], [50, 18]), T(14, -4, "VCC", 13)]
  },
  {
    id: "battery",
    name: "Battery",
    tags: "battery cell",
    w: 100,
    h: 50,
    prims: [
      L([0, 25], [40, 25]),
      L([40, 5], [40, 45]),
      L([50, 15], [50, 35]),
      L([60, 5], [60, 45]),
      L([70, 15], [70, 35]),
      L([70, 25], [100, 25]),
      T(30, -6, "+", 14)
    ]
  },
  {
    id: "dc-source",
    name: "DC source",
    tags: "voltage source dc supply",
    w: 80,
    h: 100,
    prims: [
      L([40, 0], [40, 20]),
      E(10, 20, 60, 60),
      L([40, 80], [40, 100]),
      T(34, 26, "+", 16),
      T(35, 56, "\u2212", 16)
    ]
  },
  {
    id: "ac-source",
    name: "AC source",
    tags: "ac source sine mains",
    w: 80,
    h: 100,
    prims: [
      L([40, 0], [40, 20]),
      E(10, 20, 60, 60),
      L([40, 80], [40, 100]),
      L(...arc(30, 50, 10, 180, 360, 8)),
      L(...arc(50, 50, 10, 0, 180, 8))
    ]
  },
  {
    id: "switch",
    name: "Switch",
    tags: "switch spst toggle",
    w: 100,
    h: 40,
    prims: [
      L([0, 30], [30, 30]),
      E(28, 27, 6, 6),
      L([33, 28], [68, 8]),
      E(66, 27, 6, 6),
      L([72, 30], [100, 30])
    ]
  },
  {
    id: "pushbutton",
    name: "Push button",
    tags: "button push momentary",
    w: 100,
    h: 50,
    prims: [
      L([0, 40], [30, 40]),
      E(28, 37, 6, 6),
      E(66, 37, 6, 6),
      L([72, 40], [100, 40]),
      L([25, 26], [75, 26]),
      L([50, 26], [50, 6])
    ]
  },
  {
    id: "fuse",
    name: "Fuse",
    tags: "fuse protection",
    w: 100,
    h: 40,
    prims: [...leads(25, 75), R(25, 10, 50, 20), L([25, 20], [75, 20])]
  },
  {
    id: "lamp",
    name: "Lamp",
    tags: "lamp bulb light",
    w: 100,
    h: 60,
    prims: [
      L([0, 30], [25, 30]),
      E(25, 5, 50, 50),
      L([33, 13], [67, 47]),
      L([67, 13], [33, 47]),
      L([75, 30], [100, 30])
    ]
  },
  {
    id: "motor-e",
    name: "Motor",
    tags: "motor dc electric m",
    w: 100,
    h: 60,
    prims: [L([0, 30], [25, 30]), E(25, 5, 50, 50), T(42, 18, "M", 20), L([75, 30], [100, 30])]
  },
  {
    id: "ic",
    name: "IC / MCU",
    tags: "ic chip mcu microcontroller integrated",
    w: 100,
    h: 100,
    prims: [
      R(20, 10, 60, 80),
      E(25, 14, 6, 6),
      ...[25, 40, 55, 70].flatMap((y) => [L([0, y], [20, y]), L([80, y], [100, y])])
    ]
  },
  {
    id: "connector",
    name: "Connector",
    tags: "connector header pins jack",
    w: 60,
    h: 100,
    prims: [
      R(20, 5, 30, 90),
      ...[20, 40, 60, 80].flatMap((y) => [E(30, y - 5, 10, 10), L([0, y], [20, y])])
    ]
  },
  {
    id: "crystal",
    name: "Crystal",
    tags: "crystal oscillator xtal clock",
    w: 100,
    h: 50,
    prims: [...leads(35, 65), L([35, 8], [35, 42]), R(42, 12, 16, 26), L([65, 8], [65, 42])]
  },
  {
    id: "transformer",
    name: "Transformer",
    tags: "transformer isolation",
    w: 100,
    h: 100,
    prims: [
      L(...arc(30, 20, 8, 270, 450, 6)),
      L(...arc(30, 36, 8, 270, 450, 6)),
      L(...arc(30, 52, 8, 270, 450, 6)),
      L(...arc(30, 68, 8, 270, 450, 6)),
      L([46, 10], [46, 90]),
      L([54, 10], [54, 90]),
      L(...arc(70, 20, 8, 90, 270, 6)),
      L(...arc(70, 36, 8, 90, 270, 6)),
      L(...arc(70, 52, 8, 90, 270, 6)),
      L(...arc(70, 68, 8, 90, 270, 6))
    ]
  },
  {
    id: "antenna",
    name: "Antenna",
    tags: "antenna rf radio wireless",
    w: 60,
    h: 80,
    prims: [L([30, 80], [30, 10]), L([5, 5], [30, 35], [55, 5])]
  },
  {
    id: "speaker",
    name: "Speaker",
    tags: "speaker buzzer audio",
    w: 80,
    h: 80,
    prims: [
      R(10, 28, 16, 24),
      {
        t: "line",
        pts: [
          [26, 28],
          [50, 8],
          [50, 72],
          [26, 52]
        ],
        closed: true
      },
      L(...arc(55, 40, 14, -40, 40, 6)),
      L(...arc(55, 40, 24, -40, 40, 6))
    ]
  },
  {
    id: "sensor",
    name: "Sensor",
    tags: "sensor transducer measure",
    w: 100,
    h: 70,
    prims: [
      R(15, 10, 70, 50, { round: true }),
      L(...zigzag(25, 75, 35, 8, 3)),
      L([0, 35], [15, 35]),
      L([85, 35], [100, 35])
    ]
  }
];
var mechanical = [
  {
    id: "gear",
    name: "Gear",
    tags: "gear cog spur wheel",
    w: 100,
    h: 100,
    prims: [{ t: "line", pts: gearPts(50, 50, 46, 12, 9), closed: true }, E(36, 36, 28, 28)]
  },
  {
    id: "gear-pair",
    name: "Gear pair",
    tags: "gear mesh transmission reduction",
    w: 160,
    h: 100,
    prims: [
      { t: "line", pts: gearPts(45, 50, 42, 12, 8), closed: true },
      E(35, 40, 20, 20),
      { t: "line", pts: gearPts(122, 50, 32, 9, 7), closed: true },
      E(114, 42, 16, 16)
    ]
  },
  {
    id: "bearing",
    name: "Bearing",
    tags: "bearing ball race",
    w: 100,
    h: 100,
    prims: [
      E(4, 4, 92, 92),
      E(28, 28, 44, 44),
      ...polygon(50, 50, 31, 8).map(([x, y]) => E(x - 7, y - 7, 14, 14, { fill: true }))
    ]
  },
  {
    id: "shaft",
    name: "Shaft",
    tags: "shaft axle spindle",
    w: 160,
    h: 40,
    prims: [
      R(0, 10, 160, 20),
      {
        t: "line",
        pts: [
          [-6, 20],
          [166, 20]
        ],
        dashed: true
      }
    ]
  },
  {
    id: "spring",
    name: "Spring",
    tags: "spring compression elastic",
    w: 40,
    h: 120,
    prims: [L([20, 0], [20, 12]), L(...vzigzag(20, 12, 108, 16, 6)), L([20, 108], [20, 120])]
  },
  {
    id: "damper",
    name: "Damper",
    tags: "damper dashpot shock absorber",
    w: 50,
    h: 120,
    prims: [
      L([25, 0], [25, 50]),
      L([10, 50], [40, 50]),
      L([5, 35], [5, 85], [45, 85], [45, 35]),
      L([25, 85], [25, 120])
    ]
  },
  {
    id: "motor-m",
    name: "Motor (mechanical)",
    tags: "motor actuator drive",
    w: 140,
    h: 80,
    prims: [
      R(0, 10, 90, 60, { round: true }),
      L([20, 10], [20, 70]),
      R(90, 30, 50, 20),
      T(40, 28, "M", 20)
    ]
  },
  {
    id: "piston",
    name: "Cylinder / actuator",
    tags: "piston cylinder pneumatic hydraulic actuator",
    w: 160,
    h: 60,
    prims: [
      R(0, 5, 100, 50),
      R(60, 10, 10, 40, { fill: true }),
      R(70, 25, 90, 10),
      L([20, 5], [20, 0]),
      L([80, 5], [80, 0])
    ]
  },
  {
    id: "bolt",
    name: "Bolt",
    tags: "bolt screw fastener",
    w: 140,
    h: 50,
    prims: [
      {
        t: "line",
        pts: [
          [0, 5],
          [30, 5],
          [30, 45],
          [0, 45]
        ],
        closed: true
      },
      L([10, 5], [10, 45]),
      L([20, 5], [20, 45]),
      R(30, 15, 110, 20),
      ...[50, 62, 74, 86, 98, 110, 122].map((x) => L([x, 15], [x + 6, 35]))
    ]
  },
  {
    id: "nut",
    name: "Nut",
    tags: "nut hex fastener",
    w: 100,
    h: 100,
    prims: [{ t: "line", pts: polygon(50, 50, 46, 6, 0), closed: true }, E(26, 26, 48, 48)]
  },
  {
    id: "pulley",
    name: "Pulley and belt",
    tags: "pulley belt drive",
    w: 180,
    h: 100,
    prims: [
      E(5, 10, 80, 80),
      E(37, 42, 16, 16),
      E(125, 25, 50, 50),
      E(143, 43, 14, 14),
      L([45, 10], [150, 25]),
      L([45, 90], [150, 75])
    ]
  },
  {
    id: "pivot",
    name: "Pivot / hinge",
    tags: "pivot hinge pin joint revolute",
    w: 80,
    h: 80,
    prims: [
      E(28, 6, 24, 24),
      {
        t: "line",
        pts: [
          [40, 30],
          [15, 60],
          [65, 60]
        ],
        closed: true
      },
      L([5, 60], [75, 60]),
      ...[10, 22, 34, 46, 58].map((x) => L([x, 60], [x - 8, 74]))
    ]
  },
  {
    id: "fixed-support",
    name: "Fixed support",
    tags: "fixed support ground wall clamp",
    w: 100,
    h: 40,
    prims: [
      L([0, 10], [100, 10]),
      ...[8, 22, 36, 50, 64, 78, 92].map((x) => L([x, 10], [x - 10, 30]))
    ]
  },
  {
    id: "linear-rail",
    name: "Linear rail",
    tags: "linear rail guide slide carriage",
    w: 180,
    h: 60,
    prims: [
      R(0, 35, 180, 15),
      R(60, 10, 60, 30, { round: true }),
      E(70, 34, 8, 8),
      E(102, 34, 8, 8)
    ]
  },
  {
    id: "cam",
    name: "Cam and follower",
    tags: "cam follower",
    w: 100,
    h: 130,
    prims: [E(15, 50, 70, 70), E(40, 70, 14, 14), L([50, 0], [50, 40]), E(42, 38, 16, 16)]
  },
  {
    id: "weld",
    name: "Weld symbol",
    tags: "weld joint fillet",
    w: 100,
    h: 60,
    prims: [
      L([0, 40], [100, 40]),
      {
        t: "line",
        pts: [
          [40, 40],
          [60, 40],
          [40, 20]
        ],
        closed: true,
        fill: true
      }
    ]
  }
];
var software = [
  {
    id: "module",
    name: "Module / component",
    tags: "module component package uml",
    w: 140,
    h: 90,
    prims: [R(15, 0, 125, 90), R(0, 18, 30, 14), R(0, 54, 30, 14)]
  },
  {
    id: "class",
    name: "Class",
    tags: "class object type uml",
    w: 140,
    h: 110,
    prims: [R(0, 0, 140, 110), L([0, 30], [140, 30]), L([0, 70], [140, 70])]
  },
  {
    id: "package",
    name: "Package / library",
    tags: "package library folder namespace",
    w: 140,
    h: 100,
    prims: [R(0, 0, 60, 18), R(0, 18, 140, 82)]
  },
  {
    id: "document",
    name: "Document / file",
    tags: "document file page config",
    w: 90,
    h: 110,
    prims: [
      {
        t: "line",
        pts: [
          [0, 0],
          [65, 0],
          [90, 25],
          [90, 110],
          [0, 110]
        ],
        closed: true
      },
      L([65, 0], [65, 25], [90, 25]),
      L([15, 45], [75, 45]),
      L([15, 65], [75, 65]),
      L([15, 85], [55, 85])
    ]
  },
  {
    id: "process",
    name: "Process / job",
    tags: "process job worker task",
    w: 140,
    h: 80,
    prims: [
      R(0, 0, 140, 80, { round: true }),
      { t: "line", pts: gearPts(30, 40, 16, 8, 4), closed: true }
    ]
  },
  {
    id: "actor",
    name: "User / actor",
    tags: "user actor person human",
    w: 60,
    h: 110,
    prims: [
      E(15, 0, 30, 30),
      L([30, 30], [30, 70]),
      L([5, 45], [55, 45]),
      L([30, 70], [8, 108]),
      L([30, 70], [52, 108])
    ]
  },
  {
    id: "decision",
    name: "Decision",
    tags: "decision branch if condition flowchart",
    w: 120,
    h: 80,
    prims: [{ t: "diamond", x: 0, y: 0, w: 120, h: 80 }]
  },
  {
    id: "terminator",
    name: "Start / end",
    tags: "start end terminator flowchart",
    w: 140,
    h: 60,
    prims: [R(0, 0, 140, 60, { round: true })]
  },
  {
    id: "io",
    name: "Input / output",
    tags: "input output data parallelogram flowchart",
    w: 140,
    h: 70,
    prims: [
      {
        t: "line",
        pts: [
          [25, 0],
          [140, 0],
          [115, 70],
          [0, 70]
        ],
        closed: true
      }
    ]
  },
  {
    id: "interface",
    name: "Interface",
    tags: "interface port contract lollipop",
    w: 120,
    h: 50,
    prims: [L([0, 25], [80, 25]), E(80, 5, 40, 40)]
  },
  {
    id: "repo",
    name: "Repository",
    tags: "git repository repo source",
    w: 100,
    h: 100,
    prims: [
      R(10, 0, 80, 100, { round: true }),
      E(30, 20, 14, 14),
      E(30, 66, 14, 14),
      E(58, 40, 14, 14),
      L([37, 34], [37, 66]),
      L([37, 50], [58, 47])
    ]
  },
  {
    id: "terminal",
    name: "Terminal / CLI",
    tags: "terminal cli shell console",
    w: 140,
    h: 90,
    prims: [
      R(0, 0, 140, 90, { round: true }),
      L([0, 20], [140, 20]),
      L([15, 40], [30, 52], [15, 64]),
      L([38, 64], [70, 64])
    ]
  }
];
var cylinder = (x, y, w, h) => [
  E(x, y, w, h * 0.25),
  L([x, y + h * 0.125], [x, y + h - h * 0.125]),
  L([x + w, y + h * 0.125], [x + w, y + h - h * 0.125]),
  L(
    ...arc(x + w / 2, y + h - h * 0.125, w / 2, 0, 180, 12).map(
      ([px, py]) => [px, round(y + h - h * 0.125 + (py - (y + h - h * 0.125)) * (h * 0.25) / w)]
    )
  )
];
var backend = [
  {
    id: "server",
    name: "Server",
    tags: "server host machine vm",
    w: 100,
    h: 110,
    prims: [
      R(0, 0, 100, 34, { round: true }),
      R(0, 38, 100, 34, { round: true }),
      R(0, 76, 100, 34, { round: true }),
      E(80, 12, 8, 8, { fill: true }),
      E(80, 50, 8, 8, { fill: true }),
      E(80, 88, 8, 8, { fill: true }),
      L([12, 17], [50, 17]),
      L([12, 55], [50, 55]),
      L([12, 93], [50, 93])
    ]
  },
  {
    id: "database",
    name: "Database",
    tags: "database db sql postgres storage",
    w: 100,
    h: 110,
    prims: [
      ...cylinder(0, 0, 100, 110),
      L(...arc(50, 40, 50, 0, 180, 12).map(([x, y]) => [x, round(40 + (y - 40) * 0.275)]))
    ]
  },
  {
    id: "cache",
    name: "Cache",
    tags: "cache redis memcached memory",
    w: 100,
    h: 110,
    prims: [
      ...cylinder(0, 0, 100, 110),
      {
        t: "line",
        pts: [
          [56, 36],
          [40, 62],
          [52, 62],
          [44, 88],
          [62, 56],
          [50, 56]
        ],
        closed: true,
        fill: true
      }
    ]
  },
  {
    id: "queue",
    name: "Queue",
    tags: "queue kafka rabbitmq sqs broker stream",
    w: 160,
    h: 60,
    prims: [
      R(0, 0, 160, 60, { round: true }),
      ...[30, 55, 80, 105].map((x) => R(x, 12, 16, 36, { fill: true })),
      A([125, 30], [152, 30])
    ]
  },
  {
    id: "topic",
    name: "Pub/sub topic",
    tags: "topic pubsub event bus publish subscribe",
    w: 140,
    h: 100,
    prims: [
      E(0, 30, 40, 40),
      A([40, 50], [130, 10]),
      A([40, 50], [130, 50]),
      A([40, 50], [130, 90])
    ]
  },
  {
    id: "api",
    name: "API / gateway",
    tags: "api gateway endpoint rest graphql",
    w: 120,
    h: 100,
    prims: [{ t: "line", pts: polygon(60, 50, 50, 6, 0), closed: true }, T(36, 38, "API", 20)]
  },
  {
    id: "load-balancer",
    name: "Load balancer",
    tags: "load balancer lb proxy nginx ingress",
    w: 100,
    h: 100,
    prims: [E(0, 0, 100, 100), A([20, 50], [80, 50]), A([30, 50], [75, 25]), A([30, 50], [75, 75])]
  },
  {
    id: "cloud",
    name: "Cloud",
    tags: "cloud internet aws gcp azure",
    w: 160,
    h: 100,
    prims: [
      {
        t: "line",
        pts: [
          ...arc(40, 65, 30, 90, 270, 8),
          ...arc(75, 35, 32, 200, 340, 8),
          ...arc(122, 50, 24, 250, 400, 8),
          ...arc(110, 75, 20, 0, 90, 6)
        ],
        closed: true
      }
    ]
  },
  {
    id: "container",
    name: "Container",
    tags: "container docker pod kubernetes k8s",
    w: 120,
    h: 90,
    prims: [
      R(0, 0, 120, 90),
      ...[24, 48, 72, 96].map((x) => L([x, 0], [x, 90])),
      L([0, 45], [120, 45])
    ]
  },
  {
    id: "function",
    name: "Function / lambda",
    tags: "function lambda serverless faas",
    w: 100,
    h: 100,
    prims: [R(0, 0, 100, 100, { round: true }), T(36, 26, "\u03BB", 40)]
  },
  {
    id: "bucket",
    name: "Object storage",
    tags: "bucket s3 blob object storage",
    w: 110,
    h: 100,
    prims: [E(0, 0, 110, 24), L([0, 12], [15, 100], [95, 100], [110, 12])]
  },
  {
    id: "firewall",
    name: "Firewall",
    tags: "firewall security waf",
    w: 120,
    h: 90,
    prims: [
      R(0, 0, 120, 90),
      L([0, 30], [120, 30]),
      L([0, 60], [120, 60]),
      L([40, 0], [40, 30]),
      L([80, 0], [80, 30]),
      L([20, 30], [20, 60]),
      L([60, 30], [60, 60]),
      L([100, 30], [100, 60]),
      L([40, 60], [40, 90]),
      L([80, 60], [80, 90])
    ]
  },
  {
    id: "scheduler",
    name: "Scheduler / cron",
    tags: "cron scheduler timer clock job",
    w: 100,
    h: 100,
    prims: [E(0, 0, 100, 100), L([50, 50], [50, 18]), L([50, 50], [74, 62])]
  },
  {
    id: "client",
    name: "Client",
    tags: "client app consumer laptop",
    w: 140,
    h: 100,
    prims: [
      R(15, 0, 110, 72, { round: true }),
      L([0, 82], [140, 82], [128, 100], [12, 100], [0, 82])
    ]
  }
];
var frontend = [
  {
    id: "browser",
    name: "Browser window",
    tags: "browser web page window",
    w: 160,
    h: 110,
    prims: [
      R(0, 0, 160, 110, { round: true }),
      L([0, 22], [160, 22]),
      E(8, 7, 8, 8),
      E(20, 7, 8, 8),
      E(32, 7, 8, 8),
      R(50, 5, 100, 12, { round: true })
    ]
  },
  {
    id: "phone",
    name: "Mobile screen",
    tags: "phone mobile ios android app screen",
    w: 70,
    h: 130,
    prims: [
      R(0, 0, 70, 130, { round: true }),
      R(25, 6, 20, 6, { round: true, fill: true }),
      L([25, 120], [45, 120])
    ]
  },
  {
    id: "component-ui",
    name: "UI component",
    tags: "component react vue widget",
    w: 140,
    h: 80,
    prims: [R(0, 0, 140, 80, { round: true }), T(42, 26, "</>", 24)]
  },
  {
    id: "screen",
    name: "Page / screen",
    tags: "page screen view route",
    w: 120,
    h: 150,
    prims: [
      R(0, 0, 120, 150),
      R(0, 0, 120, 24, { fill: true }),
      R(12, 36, 96, 40),
      L([12, 92], [108, 92]),
      L([12, 106], [108, 106]),
      L([12, 120], [80, 120])
    ]
  },
  {
    id: "button",
    name: "Button",
    tags: "button cta action",
    w: 120,
    h: 44,
    prims: [R(0, 0, 120, 44, { round: true, fill: true })]
  },
  {
    id: "form",
    name: "Form",
    tags: "form input field login",
    w: 140,
    h: 130,
    prims: [
      R(0, 0, 140, 130, { round: true }),
      R(15, 18, 110, 22, { round: true }),
      R(15, 52, 110, 22, { round: true }),
      R(70, 92, 55, 24, { round: true, fill: true })
    ]
  },
  {
    id: "modal",
    name: "Modal / dialog",
    tags: "modal dialog popup overlay",
    w: 160,
    h: 120,
    prims: [
      R(0, 0, 160, 120, { dashed: true }),
      R(30, 20, 100, 80, { round: true }),
      L([118, 28], [124, 34]),
      L([124, 28], [118, 34])
    ]
  },
  {
    id: "navbar",
    name: "Navigation bar",
    tags: "nav navbar menu header tabs",
    w: 180,
    h: 40,
    prims: [
      R(0, 0, 180, 40),
      E(10, 12, 16, 16),
      L([110, 20], [125, 20]),
      L([135, 20], [150, 20]),
      L([160, 20], [172, 20])
    ]
  },
  {
    id: "store",
    name: "State store",
    tags: "store state redux zustand context",
    w: 110,
    h: 90,
    prims: [
      R(0, 15, 110, 75, { round: true }),
      L([20, 15], [20, 0], [90, 0], [90, 15]),
      E(40, 38, 30, 30)
    ]
  },
  {
    id: "image",
    name: "Image",
    tags: "image picture media asset",
    w: 120,
    h: 90,
    prims: [
      R(0, 0, 120, 90),
      E(80, 14, 20, 20),
      L([0, 80], [40, 40], [70, 70], [90, 52], [120, 80])
    ]
  },
  {
    id: "list",
    name: "List / table",
    tags: "list table grid rows data",
    w: 140,
    h: 110,
    prims: [
      R(0, 0, 140, 110),
      ...[22, 44, 66, 88].map((y) => L([0, y], [140, y])),
      L([40, 0], [40, 110])
    ]
  }
];
var general = [
  { id: "box", name: "Box", tags: "box rectangle block", w: 160, h: 80, prims: [R(0, 0, 160, 80)] },
  {
    id: "rounded",
    name: "Rounded box",
    tags: "rounded box card step",
    w: 160,
    h: 80,
    prims: [R(0, 0, 160, 80, { round: true })]
  },
  {
    id: "circle",
    name: "Circle",
    tags: "circle node state",
    w: 90,
    h: 90,
    prims: [E(0, 0, 90, 90)]
  },
  {
    id: "diamond",
    name: "Diamond",
    tags: "diamond decision gateway",
    w: 110,
    h: 80,
    prims: [{ t: "diamond", x: 0, y: 0, w: 110, h: 80 }]
  },
  {
    id: "sticky",
    name: "Sticky note",
    tags: "sticky note comment",
    w: 120,
    h: 120,
    prims: [
      {
        t: "line",
        pts: [
          [0, 0],
          [120, 0],
          [120, 95],
          [95, 120],
          [0, 120]
        ],
        closed: true
      },
      L([95, 120], [95, 95], [120, 95])
    ]
  },
  {
    id: "person",
    name: "Person",
    tags: "person user team owner",
    w: 80,
    h: 100,
    prims: [E(22, 0, 36, 36), L(...arc(40, 100, 38, 180, 360, 12))]
  },
  {
    id: "check",
    name: "Done",
    tags: "check done tick ok pass",
    w: 80,
    h: 80,
    prims: [E(0, 0, 80, 80), L([20, 42], [35, 56], [62, 26])]
  },
  {
    id: "cross",
    name: "Failed",
    tags: "cross fail error no",
    w: 80,
    h: 80,
    prims: [E(0, 0, 80, 80), L([25, 25], [55, 55]), L([55, 25], [25, 55])]
  },
  {
    id: "warning",
    name: "Warning",
    tags: "warning risk caution",
    w: 90,
    h: 80,
    prims: [
      {
        t: "line",
        pts: [
          [45, 0],
          [90, 80],
          [0, 80]
        ],
        closed: true
      },
      L([45, 26], [45, 54]),
      E(42, 62, 6, 6, { fill: true })
    ]
  },
  {
    id: "milestone",
    name: "Milestone",
    tags: "milestone flag goal release",
    w: 70,
    h: 100,
    prims: [
      L([10, 100], [10, 0]),
      {
        t: "line",
        pts: [
          [10, 4],
          [65, 18],
          [10, 34]
        ],
        closed: true,
        fill: true
      }
    ]
  },
  {
    id: "timeline",
    name: "Timeline",
    tags: "timeline schedule roadmap",
    w: 220,
    h: 50,
    prims: [
      A([0, 25], [220, 25]),
      ...[30, 90, 150].map((x) => E(x - 7, 18, 14, 14, { fill: true }))
    ]
  }
];
var tag = (lib) => (i) => ({ ...i, library: lib });
var ICONS = [
  ...electrical.map(tag("electrical")),
  ...mechanical.map(tag("mechanical")),
  ...software.map(tag("software")),
  ...backend.map(tag("backend")),
  ...frontend.map(tag("frontend")),
  ...general.map(tag("general"))
];

// src/excalidraw/diagram.ts
var PALETTE = {
  black: { stroke: "#1e1e1e", fill: "#e9ecef", label: "Black" },
  red: { stroke: "#e03131", fill: "#ffc9c9", label: "Red" },
  orange: { stroke: "#f08c00", fill: "#ffec99", label: "Orange" },
  yellow: { stroke: "#e8a100", fill: "#fff3bf", label: "Yellow" },
  green: { stroke: "#2f9e44", fill: "#b2f2bb", label: "Green" },
  cyan: { stroke: "#0c8599", fill: "#99e9f2", label: "Cyan" },
  blue: { stroke: "#1971c2", fill: "#a5d8ff", label: "Blue" },
  purple: { stroke: "#9c36b5", fill: "#eebefa", label: "Purple" }
};
var PRESET_TO_PALETTE = {
  "1": "red",
  "2": "orange",
  "3": "yellow",
  "4": "green",
  "5": "cyan",
  "6": "purple"
};
function colorOf(c) {
  if (!c) return PALETTE.black;
  const name = PRESET_TO_PALETTE[c] ?? c.toLowerCase();
  if (PALETTE[name]) return PALETTE[name];
  if (/^#[0-9a-f]{3,8}$/i.test(c)) return { stroke: c, fill: c + "33" };
  return PALETTE.black;
}
var seq = 0;
function elId() {
  const bytes = new Uint8Array(10);
  crypto.getRandomValues(bytes);
  return Array.from(
    bytes,
    (b) => "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"[b % 62]
  ).join("").slice(0, 16) + seq++ % 10;
}
var seed = () => Math.floor(Math.random() * 2 ** 31);
function base(type, x, y, w, h, s = {}) {
  return {
    id: elId(),
    type,
    x: Math.round(x),
    y: Math.round(y),
    width: Math.max(1, Math.round(w)),
    height: Math.max(1, Math.round(h)),
    angle: 0,
    strokeColor: s.stroke ?? "#1e1e1e",
    backgroundColor: s.fill ?? "transparent",
    fillStyle: s.fillStyle ?? "solid",
    strokeWidth: s.strokeWidth ?? 2,
    strokeStyle: s.dashed ? "dashed" : "solid",
    roughness: s.roughness ?? 1,
    opacity: s.opacity ?? 100,
    groupIds: [],
    frameId: null,
    roundness: null,
    seed: seed(),
    version: 1,
    versionNonce: seed(),
    isDeleted: false,
    boundElements: [],
    updated: Date.now(),
    link: null,
    locked: false
  };
}
function textEl(x, y, text, opts = {}) {
  const size = opts.size ?? 20;
  const lines = text.split("\n");
  const w = opts.width ?? Math.max(...lines.map((l) => l.length)) * size * 0.55 + 4;
  const h = lines.length * size * 1.25;
  const el = base("text", x, y, w, h, { ...opts, fill: "transparent" });
  Object.assign(el, {
    text,
    rawText: text,
    originalText: text,
    fontSize: size,
    fontFamily: opts.fontFamily ?? 5,
    textAlign: opts.align ?? (opts.containerId ? "center" : "left"),
    verticalAlign: opts.containerId ? "middle" : "top",
    containerId: opts.containerId ?? null,
    lineHeight: 1.25,
    autoResize: true,
    baseline: Math.round(size * 0.9)
  });
  return el;
}
var SOURCE = "https://github.com/zsviczian/obsidian-excalidraw-plugin";
function emptyScene() {
  return {
    type: "excalidraw",
    version: 2,
    source: SOURCE,
    elements: [],
    appState: { gridSize: 20, viewBackgroundColor: "#ffffff", currentItemFontFamily: 5 },
    files: {}
  };
}
function serializeDrawing(doc, tags = ["excalidraw"]) {
  let head = doc.head;
  if (!/^---\n[\s\S]*?excalidraw-plugin:/.test(head)) {
    head = `---

excalidraw-plugin: parsed
tags: [${tags.join(", ")}]

---
==\u26A0  Switch to EXCALIDRAW VIEW in the MORE OPTIONS menu of this document. \u26A0== You can decompress Drawing data with the command palette: 'Decompress current Excalidraw file'. For more info check in plugin settings under 'Saving'

`;
  }
  head = head.replace(/# Excalidraw Data[\s\S]*$/, "").replace(/%%\s*$/, "").trimEnd();
  const texts = doc.scene.elements.filter((e) => e.type === "text" && !e.isDeleted && String(e.text ?? "").trim()).map((e) => `${String(e.text).replace(/\n/g, " ")} ^${e.id}`);
  const json = JSON.stringify(doc.scene, null, "	");
  const body = doc.compressed ? chunk(import_lz_string.default.compressToBase64(JSON.stringify(doc.scene))) : json;
  return `${head}

# Excalidraw Data

## Text Elements
${texts.join("\n\n")}

%%
## Drawing
\`\`\`${doc.compressed ? "compressed-json" : "json"}
${body}
\`\`\`
%%`;
}
function chunk(s, n = 256) {
  const out = [];
  for (let i = 0; i < s.length; i += n) out.push(s.slice(i, i + n));
  return out.join("\n\n");
}

// src/permissions/levels.ts
var BLOCK_LANG = "shipyard-permissions";
var DEFAULT_COLORS = ["green", "blue", "purple", "orange", "red", "cyan", "yellow", "black"];
var splitList = (s) => s.split(/\s*[,;]\s*/).map((x) => x.trim()).filter(Boolean);
function parsePermissions(text) {
  const spec = { levels: [] };
  let outsideIn = false;
  let cur = null;
  for (const raw of text.split("\n")) {
    const line = raw.trim();
    if (!line || line.startsWith("%%") || line.startsWith("//")) continue;
    const heading = /^#+\s+(.+)$/.exec(line);
    if (heading && !spec.levels.length && !spec.title) {
      spec.title = heading[1].trim();
      continue;
    }
    const item = /^[-*+]\s+(?:\[[ xX]\]\s+)?(.+)$/.exec(line);
    if (item) {
      if (cur) cur.permissions.push(...splitList(item[1]));
      continue;
    }
    const kv = /^([^:]+?)\s*(?:\(([^)]*)\))?\s*:\s*(.*)$/.exec(line);
    if (!kv) {
      cur = { name: line.replace(/[:\s]+$/, ""), permissions: [] };
      spec.levels.push(cur);
      continue;
    }
    const key = kv[1].trim();
    const value = kv[3].trim();
    if (/^title$/i.test(key) && !kv[2]) {
      spec.title = value;
      continue;
    }
    if (/^order$/i.test(key) && !kv[2]) {
      outsideIn = /outside|outer|most/i.test(value);
      continue;
    }
    cur = { name: key, permissions: splitList(value), ...kv[2] ? { color: kv[2].trim() } : {} };
    spec.levels.push(cur);
  }
  if (outsideIn) spec.levels.reverse();
  return spec;
}
function serializePermissions(spec) {
  const out = [];
  if (spec.title) out.push(`title: ${spec.title}`);
  for (const l of spec.levels)
    out.push(`${l.name}${l.color ? ` (${l.color})` : ""}: ${l.permissions.join(", ")}`);
  return out.join("\n");
}
function cumulative(spec) {
  const seen = [];
  return spec.levels.map((level) => {
    const inherited = [...seen];
    const own = level.permissions.filter(
      (p) => !seen.some((s) => s.toLowerCase() === p.toLowerCase())
    );
    seen.push(...own);
    return { level, own, inherited };
  });
}
function checkSpec(spec) {
  const warn = [];
  if (spec.levels.length < 2) warn.push("Add at least two levels, innermost (least access) first.");
  const names = /* @__PURE__ */ new Set();
  const owner = /* @__PURE__ */ new Map();
  for (const l of spec.levels) {
    const n = l.name.toLowerCase();
    if (names.has(n)) warn.push(`\u201C${l.name}\u201D is listed twice.`);
    names.add(n);
    if (!l.permissions.length) warn.push(`\u201C${l.name}\u201D adds no permissions of its own.`);
    for (const p of l.permissions) {
      const k = p.toLowerCase();
      if (owner.has(k))
        warn.push(`\u201C${p}\u201D is already given to ${owner.get(k)}, so ${l.name} gets it anyway.`);
      else owner.set(k, l.name);
    }
  }
  return warn;
}
function levelColor(spec, i) {
  const named = spec.levels[i].color;
  if (named) return colorOf(named);
  return PALETTE[DEFAULT_COLORS[i % DEFAULT_COLORS.length]];
}
var NAME_SIZE = 22;
var ITEM_SIZE = 15;
var LINE = 1.35;
var CHAR = 0.56;
function wrap(text, maxChars) {
  const words = text.split(/\s+/);
  const lines = [];
  let cur = "";
  for (const w of words) {
    if (cur && (cur + " " + w).length > maxChars) {
      lines.push(cur);
      cur = w;
    } else cur = cur ? `${cur} ${w}` : w;
  }
  if (cur) lines.push(cur);
  return lines;
}
function layoutRings(spec, opts = {}) {
  const show = opts.showPermissions ?? true;
  const levels = cumulative(spec);
  const lines = levels.map(({ own }) => show ? own.flatMap((p) => wrap(p, 30)) : []);
  const inner = lines[0] ?? [];
  const innerW = Math.max(
    levels[0] ? levels[0].level.name.length * NAME_SIZE * CHAR : 0,
    ...inner.map((l) => l.length * ITEM_SIZE * CHAR)
  );
  const innerH = NAME_SIZE * LINE + inner.length * ITEM_SIZE * LINE;
  const radii = [Math.max(110, Math.hypot(innerW / 2, innerH / 2) + 28)];
  for (let i = 1; i < levels.length; i++) {
    const band = 26 + NAME_SIZE * LINE + lines[i].length * ITEM_SIZE * LINE + 18;
    let r = radii[i - 1] + Math.max(64, band);
    const widest = Math.max(
      levels[i].level.name.length * NAME_SIZE * CHAR,
      ...lines[i].map((l) => l.length * ITEM_SIZE * CHAR)
    );
    const depth = 26 + NAME_SIZE * 0.6;
    while (2 * Math.sqrt(Math.max(0, 2 * r * depth - depth * depth)) < widest + 24) r += 10;
    radii.push(r);
  }
  const R2 = radii[radii.length - 1] ?? 110;
  const top = spec.title ? 70 : 0;
  const size = Math.ceil(2 * R2 + 40);
  const cx = size / 2;
  const cy = size / 2 + top;
  const rings = levels.map(({ level }, i) => {
    const c = levelColor(spec, i);
    const r = radii[i];
    const texts = [];
    if (i === 0) {
      let y = cy - innerH / 2;
      texts.push({ text: level.name, x: cx, y, size: NAME_SIZE, bold: true });
      y += NAME_SIZE * LINE;
      for (const l of lines[0]) {
        texts.push({ text: l, x: cx, y, size: ITEM_SIZE });
        y += ITEM_SIZE * LINE;
      }
    } else {
      let y = cy - r + 22;
      texts.push({ text: level.name, x: cx, y, size: NAME_SIZE, bold: true });
      y += NAME_SIZE * LINE + 2;
      for (const l of lines[i]) {
        texts.push({ text: l, x: cx, y, size: ITEM_SIZE });
        y += ITEM_SIZE * LINE;
      }
    }
    return { level, index: i, r, stroke: c.stroke, fill: c.fill, texts };
  });
  return {
    rings: rings.reverse(),
    size,
    ...spec.title ? { title: { text: spec.title, x: cx, y: 16, size: 28, bold: true } } : {}
  };
}
var esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
function ringsSvg(spec, opts = {}) {
  const L2 = layoutRings(spec, opts);
  const h = L2.size + (L2.title ? 70 : 0);
  const cx = L2.size / 2;
  const cy = L2.size / 2 + (L2.title ? 70 : 0);
  const font = opts.font ?? "ui-sans-serif, system-ui, sans-serif";
  const parts = [
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${L2.size} ${h}" width="${L2.size}" height="${h}" font-family="${esc(font)}" role="img" aria-label="${esc(
      spec.title ?? "Permission levels"
    )}">`
  ];
  if (L2.title)
    parts.push(
      `<text x="${L2.title.x}" y="${L2.title.y + L2.title.size}" font-size="${L2.title.size}" font-weight="700" text-anchor="middle" fill="currentColor">${esc(L2.title.text)}</text>`
    );
  for (const ring of L2.rings)
    parts.push(
      `<circle cx="${cx}" cy="${cy}" r="${ring.r.toFixed(1)}" fill="${opts.adaptive ? ring.stroke : ring.fill}" fill-opacity="${opts.adaptive ? 0.1 : 0.22}" stroke="${ring.stroke}" stroke-width="2.5"><title>${esc(ring.level.name)}</title></circle>`
    );
  for (const ring of L2.rings)
    for (const t of ring.texts)
      parts.push(
        `<text x="${t.x.toFixed(1)}" y="${(t.y + t.size).toFixed(1)}" font-size="${t.size}"${t.bold ? ` font-weight="700" fill="${opts.adaptive ? "currentColor" : ring.stroke}"` : ' fill="currentColor"'} text-anchor="middle">${esc(t.text)}</text>`
      );
  parts.push("</svg>");
  return parts.join("\n");
}
function permissionsTable(spec) {
  const levels = cumulative(spec);
  const head = `| Permission | ${levels.map((l) => l.level.name).join(" | ")} |`;
  const sep = `| --- | ${levels.map(() => ":---:").join(" | ")} |`;
  const rows = levels.flatMap(
    ({ own }, i) => own.map(
      (p) => `| ${p.replace(/\|/g, "\\|")} | ${levels.map((_, j) => j >= i ? "\u2713" : "").join(" | ")} |`
    )
  );
  return [head, sep, ...rows].join("\n");
}

// src/permissions/excalidraw.ts
function ringsElements(spec, origin = { x: 0, y: 0 }) {
  const L2 = layoutRings(spec);
  const cx = origin.x + L2.size / 2;
  const cy = origin.y + L2.size / 2 + (L2.title ? 70 : 0);
  const els = [];
  const group = `perm-${Math.random().toString(36).slice(2, 10)}`;
  if (L2.title) {
    const t = textEl(0, origin.y + L2.title.y, L2.title.text, { size: L2.title.size });
    t.x = Math.round(cx - t.width / 2);
    els.push(t);
  }
  for (const ring of L2.rings) {
    const e = base("ellipse", cx - ring.r, cy - ring.r, ring.r * 2, ring.r * 2, {
      stroke: ring.stroke,
      fill: ring.fill,
      opacity: 100
    });
    e.roundness = { type: 2 };
    e.customData = { shipyardLevel: ring.level.name };
    els.push(e);
  }
  for (const ring of L2.rings)
    for (const t of ring.texts) {
      const el = textEl(0, origin.y + t.y, t.text, {
        size: t.size,
        align: "center",
        stroke: t.bold ? ring.stroke : "#1e1e1e"
      });
      el.x = Math.round(origin.x + t.x - el.width / 2);
      els.push(el);
    }
  for (const e of els) e.groupIds = [group];
  return els;
}
function ringsDrawing(spec) {
  const doc = {
    head: "",
    scene: { ...emptyScene(), elements: ringsElements(spec) },
    compressed: false
  };
  return serializeDrawing(doc);
}
function ringsScene(spec) {
  const scene = {
    ...emptyScene(),
    source: "https://github.com/Jishnu-Prasad888/Shipyard",
    elements: ringsElements(spec)
  };
  return JSON.stringify(scene, null, 2);
}

// src/permissions/cli.ts
var FORMATS = ["svg", "excalidraw", "obsidian", "table", "block", "json"];
var HELP = `permission_rings \u2014 draw permission levels as nested rings

Usage: node permission_rings.mjs <spec file | -> [--format F] [--out FILE] [--title T] [--quiet]

Spec, innermost (least access) level first:
  title: App roles
  viewer: read projects, read boards
  user (blue): create tasks
  - comment
  admin: manage users
or JSON: {"title": "...", "levels": [{"name": "viewer", "permissions": ["read"], "color": "green"}]}

Formats (default from --out extension, else svg):
  svg         picture (.svg)
  excalidraw  Excalidraw scene for excalidraw.com / VS Code (.excalidraw)
  obsidian    Obsidian Excalidraw file (.excalidraw.md)
  table       Markdown who-can-do-what table
  block       \`\`\`${BLOCK_LANG} block for Shipyard notes
  json        the parsed levels
`;
function formatFor(out) {
  if (!out) return "svg";
  if (out.endsWith(".excalidraw.md")) return "obsidian";
  if (out.endsWith(".excalidraw")) return "excalidraw";
  if (out.endsWith(".json")) return "json";
  if (out.endsWith(".md")) return "block";
  return "svg";
}
function main(argv) {
  const args = [...argv];
  const flag = (name) => {
    const i = args.indexOf(name);
    if (i < 0) return void 0;
    const v = args[i + 1];
    args.splice(i, 2);
    return v;
  };
  if (args.includes("-h") || args.includes("--help") || !args.length) {
    process.stdout.write(HELP);
    return args.length ? 0 : 1;
  }
  const quiet = args.includes("--quiet");
  if (quiet) args.splice(args.indexOf("--quiet"), 1);
  const out = flag("--out");
  const title = flag("--title");
  const format = flag("--format") ?? formatFor(out);
  if (!FORMATS.includes(format))
    throw new Error(`Unknown format ${format}. Use one of: ${FORMATS.join(", ")}`);
  const src = args[0] === "-" ? readFileSync(0, "utf8") : readFileSync(args[0], "utf8");
  let spec;
  const trimmed = src.trim();
  if (trimmed.startsWith("{")) {
    const j = JSON.parse(trimmed);
    spec = {
      title: j.title,
      levels: (j.levels ?? []).map((l) => ({
        name: String(l.name),
        permissions: (l.permissions ?? []).map(String),
        ...l.color ? { color: l.color } : {}
      }))
    };
    if (j.order && /outside|outer/i.test(j.order)) spec.levels.reverse();
  } else {
    const m = new RegExp("```" + BLOCK_LANG + "\\n([\\s\\S]*?)\\n```").exec(src);
    spec = parsePermissions(m ? m[1] : src);
  }
  if (title) spec.title = title;
  if (!spec.levels.length)
    throw new Error('No levels found. Write one level per line: "viewer: read projects".');
  const text = format === "svg" ? ringsSvg(spec).replace(/currentColor/g, "#1e1e1e") : format === "excalidraw" ? ringsScene(spec) : format === "obsidian" ? ringsDrawing(spec) : format === "table" ? permissionsTable(spec) + "\n" : format === "block" ? "```" + BLOCK_LANG + "\n" + serializePermissions(spec) + "\n```\n" : JSON.stringify(spec, null, 2) + "\n";
  if (out) writeFileSync(out, text);
  else process.stdout.write(text);
  if (!quiet) {
    for (const w of checkSpec(spec)) process.stderr.write(`warning: ${w}
`);
    if (out)
      process.stderr.write(
        `wrote ${out} (${format}, ${spec.levels.length} levels: ${spec.levels.map((l) => l.name).join(" \u2282 ")})
`
      );
  }
  return 0;
}
try {
  process.exitCode = main(process.argv.slice(2));
} catch (e) {
  process.stderr.write(`error: ${e.message}
`);
  process.exitCode = 1;
}
