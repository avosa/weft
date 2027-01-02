import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-typing-dots weft-hstack",
  style: { gap: "var(--weft-space-xxs)" },
  "aria-hidden": "true"
};
import TypingDot from "./TypingDot.js";
export default _defineComponent({
  __name: "TypingDots",
  setup(__props) {
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(TypingDot, { after: "var(--weft-duration-none)" }),
        _createVNode(TypingDot, { after: "var(--weft-duration-tint)" }),
        _createVNode(TypingDot, { after: "var(--weft-duration-beat)" })
      ]);
    };
  }
});
