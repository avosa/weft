import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = {
  class: "weft-match-terms-sheet weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-none)",
    "padding-inline": "var(--weft-space-fine18)",
    "padding-block": "var(--weft-space-lg)",
    width: "100%"
  }
};
const _hoisted_2 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 400,
    color: "var(--weft-color-fgMuted)",
    "padding-top": "var(--weft-space-fine5)",
    "padding-bottom": "var(--weft-space-md)"
  }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    width: "100%",
    "padding-bottom": "var(--weft-space-fine7)",
    "justify-content": "center"
  }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 600, color: "var(--weft-color-fg)" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 600, color: "var(--weft-color-fg)" }
};
const _hoisted_6 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-hair)", width: "100%", "justify-content": "center" }
};
const _hoisted_7 = {
  class: "weft-vstack",
  style: {
    gap: "var(--weft-space-none)",
    "padding-top": "var(--weft-space-sm)",
    "padding-bottom": "var(--weft-space-xs)",
    width: "100%"
  }
};
const _hoisted_8 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    "padding-block": "var(--weft-space-fine11)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_9 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-fgMuted)" }
};
const _hoisted_10 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 600, color: "var(--weft-color-fg)" }
};
const _hoisted_11 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    "padding-block": "var(--weft-space-fine11)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_12 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-fgMuted)" }
};
const _hoisted_13 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 600, color: "var(--weft-color-fg)" }
};
const _hoisted_14 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    "padding-block": "var(--weft-space-fine11)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_15 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-fgMuted)" }
};
const _hoisted_16 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 600, color: "var(--weft-color-fg)" }
};
const _hoisted_17 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    "padding-block": "var(--weft-space-fine11)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_18 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-fgMuted)" }
};
const _hoisted_19 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    "--weft-line-limit": 1
  }
};
const _hoisted_20 = ["aria-label"];
const _hoisted_21 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-accent)",
    height: "44px",
    "align-content": "center"
  }
};
const _hoisted_22 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-footnote)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_23 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-fine9)",
    width: "100%",
    "padding-top": "var(--weft-space-lg)",
    "justify-content": "center"
  }
};
const _hoisted_24 = ["aria-label"];
const _hoisted_25 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    "padding-inline": "var(--weft-space-fine22)",
    height: "50px",
    background: "var(--weft-color-popover)",
    "border-radius": "var(--weft-radius-pill)",
    "align-content": "center"
  }
};
const _hoisted_26 = ["disabled", "aria-disabled", "aria-label"];
export default _defineComponent({
  __name: "MatchTermsSheet",
  props: {
    note: { type: String, required: true },
    oddsA: { type: String, required: true },
    oddsB: { type: String, required: true },
    shareA: { type: Number, required: false, default: 0.5 },
    tintA: { type: null, required: true },
    tintB: { type: null, required: true },
    playingLabel: { type: String, required: true },
    playing: { type: String, required: true },
    lengthLabel: { type: String, required: true },
    length: { type: String, required: true },
    rushLabel: { type: String, required: true },
    rush: { type: String, required: true },
    forfeitLabel: { type: String, required: true },
    forfeit: { type: String, required: true },
    changeForfeitLabel: { type: String, required: true },
    waitingLine: { type: String, required: false, default: "" },
    declineLabel: { type: String, required: true },
    readyLabel: { type: String, required: true },
    ready: { type: Boolean, required: false, default: false }
  },
  emits: ["decline", "ready", "changeForfeit"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.note), 1),
        _createElementVNode("div", _hoisted_3, [
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.oddsA), 1),
          _cache[3] || (_cache[3] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _createElementVNode("span", _hoisted_5, _toDisplayString(props.oddsB), 1)
        ]),
        _createElementVNode("div", _hoisted_6, [
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              height: "8px",
              flex: `${props.shareA} 1 0%`,
              "min-width": "0",
              transition: "flex-grow 0.5s ease-out",
              background: props.tintA,
              "border-radius": "var(--weft-radius-pill)"
            })
          }, [..._cache[4] || (_cache[4] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              height: "8px",
              flex: "1 1 0%",
              "min-width": "0",
              background: props.tintB,
              "border-radius": "var(--weft-radius-pill)",
              "justify-content": "center"
            })
          }, [..._cache[5] || (_cache[5] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4)
        ]),
        _createElementVNode("div", _hoisted_7, [
          _createElementVNode("div", _hoisted_8, [
            _createElementVNode("span", _hoisted_9, _toDisplayString(props.playingLabel), 1),
            _cache[6] || (_cache[6] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            _createElementVNode("span", _hoisted_10, _toDisplayString(props.playing), 1)
          ]),
          _cache[10] || (_cache[10] = _createElementVNode("hr", {
            class: "weft-divider",
            style: { "border-top-color": "var(--weft-color-border)" }
          }, null, -1)),
          _createElementVNode("div", _hoisted_11, [
            _createElementVNode("span", _hoisted_12, _toDisplayString(props.lengthLabel), 1),
            _cache[7] || (_cache[7] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            _createElementVNode("span", _hoisted_13, _toDisplayString(props.length), 1)
          ]),
          _cache[11] || (_cache[11] = _createElementVNode("hr", {
            class: "weft-divider",
            style: { "border-top-color": "var(--weft-color-border)" }
          }, null, -1)),
          _createElementVNode("div", _hoisted_14, [
            _createElementVNode("span", _hoisted_15, _toDisplayString(props.rushLabel), 1),
            _cache[8] || (_cache[8] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            _createElementVNode("span", _hoisted_16, _toDisplayString(props.rush), 1)
          ]),
          _cache[12] || (_cache[12] = _createElementVNode("hr", {
            class: "weft-divider",
            style: { "border-top-color": "var(--weft-color-border)" }
          }, null, -1)),
          _createElementVNode("div", _hoisted_17, [
            _createElementVNode("span", _hoisted_18, _toDisplayString(props.forfeitLabel), 1),
            _cache[9] || (_cache[9] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            _createElementVNode("span", _hoisted_19, _toDisplayString(props.forfeit), 1)
          ]),
          _cache[13] || (_cache[13] = _createElementVNode("hr", {
            class: "weft-divider",
            style: { "border-top-color": "var(--weft-color-border)" }
          }, null, -1))
        ]),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("changeForfeit")),
          "aria-label": props.changeForfeitLabel
        }, [
          _createElementVNode("span", _hoisted_21, _toDisplayString(props.changeForfeitLabel), 1)
        ], 8, _hoisted_20),
        !(props.waitingLine.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_22, _toDisplayString(props.waitingLine), 1)) : _createCommentVNode("v-if", true),
        _createElementVNode("div", _hoisted_23, [
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[1] || (_cache[1] = ($event) => emit("decline")),
            "aria-label": props.declineLabel
          }, [
            _createElementVNode("span", _hoisted_25, _toDisplayString(props.declineLabel), 1)
          ], 8, _hoisted_24),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[2] || (_cache[2] = ($event) => emit("ready")),
            disabled: props.ready,
            "aria-disabled": props.ready,
            style: _normalizeStyle({ "pointer-events": props.ready ? "none" : "auto", flex: "1 1 0%", "min-width": "0" }),
            "aria-label": props.readyLabel
          }, [
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-callout)",
                "font-weight": 700,
                color: "var(--weft-color-ink)",
                width: "100%",
                height: "50px",
                background: "var(--weft-color-accent)",
                "border-radius": "var(--weft-radius-pill)",
                opacity: props.ready ? 0.5 : 1,
                "text-align": "center",
                "align-content": "center"
              })
            }, _toDisplayString(props.readyLabel), 5)
          ], 12, _hoisted_26)
        ])
      ]);
    };
  }
});
