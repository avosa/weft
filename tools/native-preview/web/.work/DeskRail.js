import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
export default _defineComponent({
  __name: "DeskRail",
  props: {
    label: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-desk-rail weft-vstack",
        style: {
          gap: "var(--weft-space-xs)",
          padding: "var(--weft-space-sm)",
          width: "232px",
          height: "100%",
          background: "var(--weft-color-surface)",
          "justify-content": "center"
        },
        "aria-label": props.label
      }, [
        _renderSlot(_ctx.$slots, "head"),
        _renderSlot(_ctx.$slots, "places"),
        _renderSlot(_ctx.$slots, "act"),
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _renderSlot(_ctx.$slots, "foot")
      ], 8, _hoisted_1);
    };
  }
});
