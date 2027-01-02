import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, unref as _unref, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
import { weftTaps } from "./weft-width.ts";
export default _defineComponent({
  __name: "Tappable",
  props: {
    label: { type: String, required: true }
  },
  emits: ["tap", "doubleTap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-tappable weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => _unref(weftTaps)($event, () => emit("tap"), () => emit("doubleTap"))),
        "aria-label": props.label
      }, [
        _renderSlot(_ctx.$slots, "default")
      ], 8, _hoisted_1);
    };
  }
});
