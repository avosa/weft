import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock } from "vue";
const _hoisted_1 = {
  class: "weft-not-here-for-you weft-vstack",
  style: {
    gap: "var(--weft-space-none)",
    padding: "var(--weft-space-lg)",
    width: "100%",
    height: "100%",
    background: "var(--weft-color-canvas)",
    "justify-content": "center"
  }
};
const _hoisted_2 = {
  class: "weft-zstack",
  style: {
    width: "180px",
    height: "180px",
    flex: "none",
    border: "14px solid var(--weft-color-iris)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: { gap: "var(--weft-space-none)", width: "130px" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-largeTitle)", color: "var(--weft-color-fg)" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-fgMuted)",
    "text-align": "center"
  }
};
const _hoisted_6 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-largeTitle)",
    color: "var(--weft-color-fg)",
    "text-align": "center",
    padding: "var(--weft-space-lg)"
  },
  role: "heading",
  "aria-level": "2"
};
const _hoisted_7 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    color: "var(--weft-color-fgMuted)",
    "text-align": "center",
    padding: "var(--weft-space-md)"
  }
};
const _hoisted_8 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    color: "var(--weft-color-fgSubtle)",
    "text-align": "center",
    padding: "var(--weft-space-lg)"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "NotHereForYou",
  props: {
    floorHere: { type: String, required: false, default: "" },
    floorWord: { type: String, required: true },
    said: { type: String, required: true },
    why: { type: String, required: true },
    whenBack: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", _hoisted_3, [
            !(props.floorHere.length === 0) ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [
              _createElementVNode("span", _hoisted_4, _toDisplayString(props.floorHere), 1),
              _createElementVNode("span", _hoisted_5, _toDisplayString(props.floorWord), 1)
            ], 64)) : (_openBlock(), _createBlock(Icon, {
              key: 1,
              name: "globe",
              tint: "var(--weft-color-iris)"
            }))
          ])
        ]),
        _createElementVNode("span", _hoisted_6, _toDisplayString(props.said), 1),
        _createElementVNode("span", _hoisted_7, _toDisplayString(props.why), 1),
        _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _createElementVNode("span", _hoisted_8, _toDisplayString(props.whenBack), 1)
      ]);
    };
  }
});
