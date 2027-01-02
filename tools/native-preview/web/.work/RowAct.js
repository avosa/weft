import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "RowAct",
  props: {
    mark: { type: String, required: true },
    label: { type: String, required: true },
    on: { type: Boolean, required: false, default: false },
    ending: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-row-act weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.label
      }, [
        _createElementVNode("div", {
          class: "weft-zstack",
          style: _normalizeStyle({
            width: "36px",
            height: "36px",
            background: props.ending ? "var(--weft-color-coralSoft)" : props.on ? "var(--weft-color-irisSoft)" : "var(--weft-color-surface)",
            "border-radius": "var(--weft-radius-pill)",
            border: `${1}px solid ${props.on || props.ending ? "var(--weft-color-clear)" : "var(--weft-color-border)"}`
          })
        }, [
          _createVNode(Icon, {
            name: props.mark,
            tint: props.ending ? "var(--weft-color-coral)" : props.on ? "var(--weft-color-accent)" : "var(--weft-color-fg)",
            size: 13
          }, null, 8, ["name", "tint"])
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
