import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xxs)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-fg)",
    "--weft-line-limit": 1
  }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)", "--weft-line-limit": 1 }
};
const _hoisted_5 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 700,
    color: "var(--weft-color-fgMuted)",
    "font-variant-numeric": "tabular-nums"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "ReplayRow",
  props: {
    kind: { type: String, required: true },
    what: { type: String, required: true },
    who: { type: String, required: false, default: "" },
    clock: { type: String, required: true },
    playing: { type: Boolean, required: false, default: false },
    label: { type: String, required: true }
  },
  emits: ["play"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-replay-row weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("play")),
        style: { width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", {
          class: "weft-hstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-sm)",
            "padding-inline": "var(--weft-space-snug)",
            height: "60px",
            width: "100%",
            background: props.playing ? "var(--weft-color-irisSoft)" : "var(--weft-color-clear)",
            "border-radius": "var(--weft-radius-sm)",
            "justify-content": "center"
          })
        }, [
          _createElementVNode("div", {
            class: "weft-zstack",
            style: _normalizeStyle({
              width: "46px",
              flex: "none",
              height: "46px",
              background: props.kind === "round" ? "var(--weft-color-irisSoft)" : props.kind === "gift" ? "var(--weft-color-warningSoft)" : "var(--weft-color-surface2)",
              "border-radius": "var(--weft-radius-sm)"
            })
          }, [
            _createVNode(Icon, {
              name: "play",
              tint: "var(--weft-color-fg)",
              size: 13
            })
          ], 4),
          _createElementVNode("div", _hoisted_2, [
            _createElementVNode("span", _hoisted_3, _toDisplayString(props.what), 1),
            !(props.who.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.who), 1)) : _createCommentVNode("v-if", true)
          ]),
          _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _createElementVNode("span", _hoisted_5, _toDisplayString(props.clock), 1)
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
