import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
import { computed } from "vue";
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "BigAction",
  props: {
    label: { type: String, required: true },
    mark: { type: String, required: false, default: "" },
    enabled: { type: Boolean, required: false, default: true },
    filled: { type: Boolean, required: false, default: true }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    const fill = computed(() => props.enabled ? props.filled ? "var(--weft-color-accent)" : "var(--weft-color-surface)" : "var(--weft-color-fgSubtle)");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-big-action weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        style: { width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", {
          class: "weft-hstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-xs)",
            width: "100%",
            height: "54px",
            background: fill.value,
            "border-radius": "var(--weft-radius-pill)",
            "justify-content": "center"
          })
        }, [
          _renderSlot(_ctx.$slots, "default"),
          !(props.mark.length === 0) ? (_openBlock(), _createBlock(Icon, {
            key: 0,
            name: props.mark,
            tint: props.filled ? "var(--weft-color-onAccent)" : "var(--weft-color-fg)"
          }, null, 8, ["name", "tint"])) : _createCommentVNode("v-if", true),
          _createElementVNode("span", {
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-headline)",
              "font-weight": 700,
              color: props.filled ? "var(--weft-color-onAccent)" : "var(--weft-color-fg)"
            })
          }, _toDisplayString(props.label), 5)
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
