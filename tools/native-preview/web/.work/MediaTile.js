import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString, createElementBlock as _createElementBlock, normalizeStyle as _normalizeStyle } from "vue";
const _hoisted_1 = {
  key: 1,
  class: "weft-text",
  style: {
    font: "var(--weft-type-micro)",
    "font-weight": 600,
    color: "var(--weft-color-onMedia)",
    "padding-inline": "var(--weft-space-xxs)",
    background: "var(--weft-color-inkSoft)",
    "border-radius": "var(--weft-radius-pill)",
    padding: "var(--weft-space-xxs)"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "MediaTile",
  props: {
    side: { type: Number, required: true },
    ringed: { type: Boolean, required: false, default: false },
    clip: { type: Boolean, required: false, default: false },
    posted: { type: Boolean, required: false, default: false },
    runs: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-media-tile weft-zstack",
        style: _normalizeStyle({
          "align-items": "flex-end",
          "justify-content": "flex-end",
          width: `${props.side}px`,
          height: `${props.side}px`,
          background: "var(--weft-color-surface2)",
          "border-radius": "var(--weft-radius-sm)",
          border: `${2}px solid ${props.ringed ? "var(--weft-color-iris)" : "var(--weft-color-clear)"}`
        })
      }, [
        _renderSlot(_ctx.$slots, "picture"),
        props.clip && !props.posted ? (_openBlock(), _createBlock(Icon, {
          key: 0,
          name: "play",
          tint: "var(--weft-color-fgMuted)"
        })) : _createCommentVNode("v-if", true),
        !(props.runs.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_1, _toDisplayString(props.runs), 1)) : _createCommentVNode("v-if", true)
      ], 4);
    };
  }
});
