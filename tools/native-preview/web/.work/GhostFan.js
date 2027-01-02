import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-ghost-fan weft-zstack",
  style: { width: "92px", height: "104px" }
};
import GhostCover from "./GhostCover.js";
export default _defineComponent({
  __name: "GhostFan",
  setup(__props) {
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(GhostCover, {
          turned: 0,
          over: 0,
          faded: 1
        }),
        _createVNode(GhostCover, {
          turned: 6,
          over: 6,
          faded: 0.72
        }),
        _createVNode(GhostCover, {
          turned: 12,
          over: 12,
          faded: 0.44
        })
      ]);
    };
  }
});
