import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 800,
    color: "var(--weft-color-onMedia)",
    "font-variant-numeric": "tabular-nums"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "QueueMark",
  props: {
    place: { type: String, required: true },
    declined: { type: Boolean, required: false, default: false },
    label: { type: String, required: true }
  },
  emits: ["withdraw"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-queue-mark weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("withdraw")),
        "aria-label": props.label
      }, [
        _createElementVNode("div", {
          class: "weft-hstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-xs)",
            "padding-inline": "var(--weft-space-sm)",
            height: "34px",
            background: "var(--weft-color-onMediaFaint)",
            "border-radius": "var(--weft-radius-pill)",
            opacity: props.declined ? 0.6 : 1
          })
        }, [
          _createVNode(Icon, {
            name: "hand",
            tint: props.declined ? "var(--weft-color-onMediaMuted)" : "var(--weft-color-lime)",
            size: 14
          }, null, 8, ["tint"]),
          !props.declined ? (_openBlock(), _createElementBlock("span", _hoisted_2, _toDisplayString(props.place), 1)) : _createCommentVNode("v-if", true)
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
