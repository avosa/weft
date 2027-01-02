import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = {
  class: "weft-lane-arrival weft-hstack",
  style: { gap: "var(--weft-space-xs)" }
};
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    width: "24px",
    flex: "none",
    height: "24px",
    background: "var(--weft-color-onMediaFaint)",
    "border-radius": "var(--weft-radius-pill)",
    "justify-content": "center"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    "font-weight": 600,
    color: "var(--weft-color-onMediaMuted)",
    "--weft-line-limit": 1
  }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-micro)", "font-weight": 800, color: "var(--weft-color-onMediaMuted)" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "LaneArrival",
  props: {
    said: { type: String, required: true },
    more: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(Icon, {
            name: "hand",
            tint: "var(--weft-color-onMedia)",
            size: 13
          })
        ]),
        _createElementVNode("span", _hoisted_3, _toDisplayString(props.said), 1),
        !(props.more.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.more), 1)) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
