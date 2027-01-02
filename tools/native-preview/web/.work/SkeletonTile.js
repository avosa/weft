import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-skeleton-tile weft-zstack",
  style: { "aspect-ratio": 0.6, width: "100%" },
  "aria-hidden": "true"
};
import Shimmer from "./Shimmer.js";
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "SkeletonTile",
  props: {
    mark: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(Shimmer, { radius: "var(--weft-radius-md)" }),
        !(props.mark.length === 0) ? (_openBlock(), _createBlock(Icon, {
          key: 0,
          name: props.mark,
          tint: "var(--weft-color-fgSubtle)"
        }, null, 8, ["name"])) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
