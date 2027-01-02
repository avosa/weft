import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, renderSlot as _renderSlot, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = {
  class: "weft-starred-row weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-xxs)",
    "padding-block": "var(--weft-space-xxs)",
    width: "100%"
  }
};
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-none)", width: "100%" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    "--weft-line-limit": 1
  }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_5 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-body)", color: "var(--weft-color-fg)", "--weft-line-limit": 3 }
};
export default _defineComponent({
  __name: "StarredRow",
  props: {
    who: { type: String, required: true },
    when: { type: String, required: true },
    said: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.who), 1),
          _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.when), 1)
        ]),
        _renderSlot(_ctx.$slots, "media"),
        !(props.said.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_5, _toDisplayString(props.said), 1)) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
