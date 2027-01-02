import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, unref as _unref, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString, createVNode as _createVNode } from "vue";
const _hoisted_1 = {
  class: "weft-match-tile-chrome weft-zstack",
  style: { "align-items": "flex-start", "justify-content": "flex-start", width: "100%", height: "100%" }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-none)",
    width: "100%",
    height: "100%",
    "justify-content": "center"
  }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-none)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-fine3)",
    padding: "var(--weft-space-snug)"
  }
};
const _hoisted_5 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-fine5)",
    "padding-inline-start": "var(--weft-space-fine3)",
    "padding-inline-end": "var(--weft-space-fine9)",
    height: "22px",
    flex: "none",
    background: "var(--weft-color-inkMuted)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_6 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 700,
    color: "var(--weft-color-onMedia)",
    "--weft-line-limit": 1
  }
};
const _hoisted_7 = ["aria-label"];
const _hoisted_8 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 800,
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_9 = {
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", "font-weight": 800, color: "var(--weft-color-ink)" }
};
import { ref } from "vue";
const Icon = { name: "Icon", render: () => null };
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "MatchTileChrome",
  props: {
    tag: { type: Boolean, required: false, default: false },
    rank: { type: String, required: false, default: "" },
    name: { type: String, required: true },
    score: { type: String, required: false, default: "" },
    scoreOut: { type: Boolean, required: false, default: false },
    col: { type: null, required: false, default: "var(--weft-color-accent)" },
    tint: { type: null, required: false, default: "var(--weft-color-onMedia)" },
    deep: { type: null, required: false, default: "var(--weft-color-irisDeep)" },
    info: { type: Boolean, required: false, default: false },
    infoLabel: { type: String, required: false, default: "" },
    edge: { type: String, required: false, default: "plain" },
    pulse: { type: Boolean, required: false, default: false },
    dim: { type: Boolean, required: false, default: false },
    toastInitial: { type: String, required: false, default: "" },
    toastTint: { type: null, required: false, default: "var(--weft-color-accent)" },
    toastPoints: { type: String, required: false, default: "" },
    above: { type: Number, required: false, default: 8 },
    intro: { type: Boolean, required: false, default: false },
    introBig: { type: String, required: false, default: "" },
    introLine: { type: String, required: false, default: "" },
    introLarge: { type: Boolean, required: false, default: false },
    introRight: { type: Boolean, required: false, default: false },
    won: { type: Boolean, required: false, default: false },
    winnerLabel: { type: String, required: false, default: "" }
  },
  emits: ["info"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    const popped = useWeftLoop("var(--weft-duration-liquid)", "once", 0, 0, () => !(props.toastPoints.length === 0));
    const beat = useWeftLoop("var(--weft-duration-pulse)", "over");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", {
          class: "weft-hstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-none)",
            width: "100%",
            height: "100%",
            background: props.intro ? "var(--weft-gradient-scrim)" : props.dim ? "var(--weft-color-inkMuted)" : "var(--weft-color-clear)",
            border: `${props.edge === "win" ? 3 : props.edge === "loud" ? 2 : 1}px solid ${props.edge === "win" ? props.col : props.edge === "loud" ? "var(--weft-color-lime)" : "var(--weft-color-onMediaHairline)"}`,
            "justify-content": "center"
          })
        }, [..._cache[1] || (_cache[1] = [
          _createElementVNode("div", { class: "weft-spacer" }, null, -1)
        ])], 4),
        props.pulse ? (_openBlock(), _createElementBlock("div", {
          key: 0,
          class: "weft-hstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-none)",
            width: "100%",
            height: "100%",
            border: "3px solid var(--weft-color-coral)",
            opacity: 0.25 + _unref(beat) * 0.75,
            "justify-content": "center"
          })
        }, [..._cache[2] || (_cache[2] = [
          _createElementVNode("div", { class: "weft-spacer" }, null, -1)
        ])], 4)) : _createCommentVNode("v-if", true),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", _hoisted_3, [
            props.tag ? (_openBlock(), _createElementBlock("div", _hoisted_4, [
              _createElementVNode("div", _hoisted_5, [
                _createElementVNode("span", {
                  class: "weft-text",
                  style: _normalizeStyle({
                    font: "var(--weft-type-caption)",
                    "font-weight": 800,
                    color: "var(--weft-color-ink)",
                    width: "17px",
                    flex: "none",
                    height: "17px",
                    background: props.col,
                    "border-radius": "var(--weft-radius-pill)",
                    "text-align": "center",
                    "align-content": "center"
                  })
                }, _toDisplayString(props.rank), 5),
                _createElementVNode("span", _hoisted_6, _toDisplayString(props.name), 1),
                !props.scoreOut ? (_openBlock(), _createElementBlock("span", {
                  key: 0,
                  class: "weft-text",
                  style: _normalizeStyle({
                    font: "var(--weft-type-caption)",
                    "font-weight": 600,
                    color: props.tint,
                    "font-variant-numeric": "tabular-nums"
                  })
                }, _toDisplayString(props.score), 5)) : _createCommentVNode("v-if", true)
              ]),
              props.scoreOut ? (_openBlock(), _createElementBlock("span", {
                key: 0,
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-caption)",
                  "font-weight": 700,
                  color: props.tint,
                  "font-variant-numeric": "tabular-nums",
                  "padding-inline": "var(--weft-space-xs)",
                  height: "19px",
                  flex: "none",
                  background: "var(--weft-color-inkMuted)",
                  "border-radius": "var(--weft-radius-pill)",
                  "align-content": "center"
                })
              }, _toDisplayString(props.score), 5)) : _createCommentVNode("v-if", true)
            ])) : _createCommentVNode("v-if", true),
            _cache[3] || (_cache[3] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            props.info ? (_openBlock(), _createElementBlock("button", {
              key: 1,
              class: "weft-button",
              type: "button",
              onClick: _cache[0] || (_cache[0] = ($event) => emit("info")),
              style: { width: "34px", flex: "none", height: "34px" },
              "aria-label": props.infoLabel
            }, [
              _createElementVNode("div", {
                class: "weft-zstack",
                style: _normalizeStyle({
                  width: "23px",
                  height: "23px",
                  background: props.deep,
                  "border-radius": "var(--weft-radius-pill)"
                })
              }, [
                _createVNode(Icon, {
                  name: "info",
                  tint: "var(--weft-color-onMedia)",
                  size: 15
                })
              ], 4)
            ], 8, _hoisted_7)) : _createCommentVNode("v-if", true)
          ]),
          _cache[4] || (_cache[4] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          !(props.toastPoints.length === 0) ? (_openBlock(), _createElementBlock("div", {
            key: 0,
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-snug)",
              "padding-inline-start": "var(--weft-space-hair)",
              "padding-inline-end": "var(--weft-space-fine9)",
              height: "24px",
              flex: "none",
              background: "var(--weft-color-popover)",
              "border-radius": "var(--weft-radius-pill)",
              border: "1px solid var(--weft-color-onMediaHairline)",
              transform: `translate(${(_unref(popped) - 1) * 30}px, 0px) scale(${0.9 + _unref(popped) * 0.1})`,
              opacity: _unref(popped),
              "padding-bottom": props.above
            })
          }, [
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-caption)",
                "font-weight": 700,
                color: "var(--weft-color-fg)",
                width: "20px",
                flex: "none",
                height: "20px",
                background: props.toastTint,
                "border-radius": "var(--weft-radius-pill)",
                "text-align": "center",
                "align-content": "center"
              })
            }, _toDisplayString(props.toastInitial), 5),
            _createVNode(Icon, {
              name: "gift",
              tint: "var(--weft-color-warningEmphasis)",
              size: 12
            }),
            _createElementVNode("span", _hoisted_8, _toDisplayString(props.toastPoints), 1)
          ], 4)) : _createCommentVNode("v-if", true),
          props.intro ? (_openBlock(), _createElementBlock("div", {
            key: 1,
            class: "weft-vstack",
            style: _normalizeStyle({
              "align-items": props.introRight ? "trailing" : "leading",
              gap: "var(--weft-space-fine5)",
              width: "100%",
              "padding-inline": "var(--weft-space-fine10)",
              "padding-bottom": props.above
            })
          }, [
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: props.introLarge ? "var(--weft-type-largeTitle)" : "var(--weft-type-title)",
                "font-weight": 800,
                color: "var(--weft-color-onMedia)",
                "--weft-line-limit": 1
              })
            }, _toDisplayString(props.introBig), 5),
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-caption)",
                "font-weight": 600,
                color: props.tint,
                "--weft-line-limit": 1
              })
            }, _toDisplayString(props.introLine), 5)
          ], 4)) : _createCommentVNode("v-if", true),
          props.won ? (_openBlock(), _createElementBlock("div", {
            key: 2,
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-snug)",
              "padding-inline-start": "var(--weft-space-fine11)",
              "padding-inline-end": "var(--weft-space-fine15)",
              height: "34px",
              flex: "none",
              background: "var(--weft-color-onMedia)",
              "border-radius": "var(--weft-radius-pill)",
              transform: `scale(${0.2 + _unref(popped) * 0.8})`,
              opacity: _unref(popped),
              width: "100%",
              "padding-bottom": props.above,
              "justify-content": "center"
            })
          }, [
            _createVNode(Icon, {
              name: "crown",
              tint: "var(--weft-color-warningEmphasis)",
              size: 19
            }),
            _createElementVNode("span", _hoisted_9, _toDisplayString(props.winnerLabel), 1)
          ], 4)) : _createCommentVNode("v-if", true)
        ])
      ]);
    };
  }
});
