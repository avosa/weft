import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, createVNode as _createVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-match-boost-sheet weft-vstack",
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
    "padding-top": "var(--weft-space-xxs)",
    "padding-bottom": "var(--weft-space-fine10)"
  }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-sm)",
    "padding-block": "var(--weft-space-fine9)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_4 = {
  class: "weft-zstack",
  style: {
    width: "44px",
    flex: "none",
    height: "44px",
    background: "var(--weft-color-popover)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_5 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-hair)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_6 = {
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", color: "var(--weft-color-fg)" }
};
const _hoisted_7 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-fgMuted)" }
};
const _hoisted_8 = ["disabled", "aria-disabled", "aria-label"];
const _hoisted_9 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-sm)",
    "padding-block": "var(--weft-space-fine9)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_10 = {
  class: "weft-zstack",
  style: {
    width: "44px",
    flex: "none",
    height: "44px",
    background: "var(--weft-color-popover)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_11 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-hair)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_12 = {
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", color: "var(--weft-color-fg)" }
};
const _hoisted_13 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-fgMuted)" }
};
const _hoisted_14 = ["disabled", "aria-disabled", "aria-label"];
const _hoisted_15 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-sm)",
    "padding-block": "var(--weft-space-fine9)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_16 = {
  class: "weft-zstack",
  style: {
    width: "44px",
    flex: "none",
    height: "44px",
    background: "var(--weft-color-popover)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_17 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-hair)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_18 = {
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", color: "var(--weft-color-fg)" }
};
const _hoisted_19 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-fgMuted)" }
};
const _hoisted_20 = ["disabled", "aria-disabled", "aria-label"];
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "MatchBoostSheet",
  props: {
    sub: { type: String, required: true },
    surgeTitle: { type: String, required: true },
    surgeSub: { type: String, required: true },
    encoreTitle: { type: String, required: true },
    encoreSub: { type: String, required: true },
    extraTitle: { type: String, required: true },
    extraSub: { type: String, required: true },
    playLabel: { type: String, required: true },
    canSurge: { type: Boolean, required: false, default: true },
    canEncore: { type: Boolean, required: false, default: true },
    canExtra: { type: Boolean, required: false, default: true },
    charged: { type: Boolean, required: false, default: true }
  },
  emits: ["play"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.sub), 1),
        _createElementVNode("div", _hoisted_3, [
          _createElementVNode("div", _hoisted_4, [
            _createVNode(Icon, {
              name: "bolt",
              tint: "var(--weft-color-fg)",
              size: 18
            })
          ]),
          _createElementVNode("div", _hoisted_5, [
            _createElementVNode("span", _hoisted_6, _toDisplayString(props.surgeTitle), 1),
            _createElementVNode("span", _hoisted_7, _toDisplayString(props.surgeSub), 1)
          ]),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[0] || (_cache[0] = ($event) => emit("play", "surge")),
            disabled: !props.charged || !props.canSurge,
            "aria-disabled": !props.charged || !props.canSurge,
            style: _normalizeStyle({ "pointer-events": !props.charged || !props.canSurge ? "none" : "auto" }),
            "aria-label": props.playLabel
          }, [
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-callout)",
                "font-weight": 700,
                color: "var(--weft-color-ink)",
                "padding-inline": "var(--weft-space-lg)",
                height: "44px",
                background: "var(--weft-color-accent)",
                "border-radius": "var(--weft-radius-pill)",
                opacity: props.charged && props.canSurge ? 1 : 0.4,
                "align-content": "center"
              })
            }, _toDisplayString(props.playLabel), 5)
          ], 12, _hoisted_8)
        ]),
        _createElementVNode("div", _hoisted_9, [
          _createElementVNode("div", _hoisted_10, [
            _createVNode(Icon, {
              name: "users",
              tint: "var(--weft-color-fg)",
              size: 18
            })
          ]),
          _createElementVNode("div", _hoisted_11, [
            _createElementVNode("span", _hoisted_12, _toDisplayString(props.encoreTitle), 1),
            _createElementVNode("span", _hoisted_13, _toDisplayString(props.encoreSub), 1)
          ]),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[1] || (_cache[1] = ($event) => emit("play", "encore")),
            disabled: !props.charged || !props.canEncore,
            "aria-disabled": !props.charged || !props.canEncore,
            style: _normalizeStyle({ "pointer-events": !props.charged || !props.canEncore ? "none" : "auto" }),
            "aria-label": props.playLabel
          }, [
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-callout)",
                "font-weight": 700,
                color: "var(--weft-color-ink)",
                "padding-inline": "var(--weft-space-lg)",
                height: "44px",
                background: "var(--weft-color-accent)",
                "border-radius": "var(--weft-radius-pill)",
                opacity: props.charged && props.canEncore ? 1 : 0.4,
                "align-content": "center"
              })
            }, _toDisplayString(props.playLabel), 5)
          ], 12, _hoisted_14)
        ]),
        _createElementVNode("div", _hoisted_15, [
          _createElementVNode("div", _hoisted_16, [
            _createVNode(Icon, {
              name: "clock",
              tint: "var(--weft-color-fg)",
              size: 18
            })
          ]),
          _createElementVNode("div", _hoisted_17, [
            _createElementVNode("span", _hoisted_18, _toDisplayString(props.extraTitle), 1),
            _createElementVNode("span", _hoisted_19, _toDisplayString(props.extraSub), 1)
          ]),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[2] || (_cache[2] = ($event) => emit("play", "extra_time")),
            disabled: !props.charged || !props.canExtra,
            "aria-disabled": !props.charged || !props.canExtra,
            style: _normalizeStyle({ "pointer-events": !props.charged || !props.canExtra ? "none" : "auto" }),
            "aria-label": props.playLabel
          }, [
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-callout)",
                "font-weight": 700,
                color: "var(--weft-color-ink)",
                "padding-inline": "var(--weft-space-lg)",
                height: "44px",
                background: "var(--weft-color-accent)",
                "border-radius": "var(--weft-radius-pill)",
                opacity: props.charged && props.canExtra ? 1 : 0.4,
                "align-content": "center"
              })
            }, _toDisplayString(props.playLabel), 5)
          ], 12, _hoisted_20)
        ])
      ]);
    };
  }
});
