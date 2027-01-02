import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label", "aria-pressed"];
const _hoisted_2 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 700,
    color: "var(--weft-color-fg)",
    "--weft-line-limit": 1
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "ActionTile",
  props: {
    mark: { type: String, required: false, default: "" },
    word: { type: String, required: true },
    label: { type: String, required: true },
    on: { type: Boolean, required: false, default: false },
    danger: { type: Boolean, required: false, default: false },
    dimmed: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-action-tile weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        style: { width: "100%" },
        "aria-label": props.label,
        "aria-pressed": props.on
      }, [
        _createElementVNode("div", {
          class: "weft-vstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-xs)",
            width: "100%",
            "padding-top": "var(--weft-space-fine14)",
            "padding-bottom": "var(--weft-space-fine10)",
            background: props.on ? "var(--weft-color-irisSoft)" : "var(--weft-color-surface2)",
            "border-radius": "var(--weft-radius-sm)",
            border: `${1.5}px solid ${props.on ? "var(--weft-color-accent)" : "var(--weft-color-clear)"}`,
            opacity: props.dimmed ? 0.38 : 1
          })
        }, [
          _renderSlot(_ctx.$slots, "default"),
          !(props.mark.length === 0) ? (_openBlock(), _createBlock(Icon, {
            key: 0,
            name: props.mark,
            tint: props.danger ? "var(--weft-color-coral)" : props.on ? "var(--weft-color-accent)" : "var(--weft-color-fg)"
          }, null, 8, ["name", "tint"])) : _createCommentVNode("v-if", true),
          _createElementVNode("span", _hoisted_2, _toDisplayString(props.word), 1)
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
