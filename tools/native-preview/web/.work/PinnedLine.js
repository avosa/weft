import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 700, color: "var(--weft-color-onMediaMuted)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-onMedia)", "--weft-line-limit": 2 }
};
import GlassControl from "./GlassControl.js";
const WeftPersonFace = { name: "WeftPersonFace", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "PinnedLine",
  props: {
    from: { type: String, required: true },
    text: { type: String, required: true },
    label: { type: String, required: true },
    canLower: { type: Boolean, required: false, default: false },
    lowerLabel: { type: String, required: false, default: "" }
  },
  emits: ["lower"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-pinned-line weft-hstack",
        style: {
          "align-items": "flex-start",
          gap: "var(--weft-space-xs)",
          padding: "var(--weft-space-xs)",
          width: "100%",
          "justify-content": "center"
        },
        "aria-label": props.label,
        role: "group"
      }, [
        _createVNode(Icon, {
          name: "pin",
          tint: "var(--weft-color-irisSoft)",
          size: 13
        }),
        _createVNode(WeftPersonFace, {
          name: props.from
        }, null, 8, ["name"]),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.from), 1),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.text), 1)
        ]),
        props.canLower ? (_openBlock(), _createBlock(GlassControl, {
          key: 0,
          mark: "x",
          label: props.lowerLabel,
          small: true,
          onTap: _cache[0] || (_cache[0] = ($event) => emit("lower"))
        }, null, 8, ["label"])) : _createCommentVNode("v-if", true)
      ], 8, _hoisted_1);
    };
  }
});
