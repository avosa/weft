import { defineComponent as _defineComponent } from "vue";
import { renderList as _renderList, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, renderSlot as _renderSlot, normalizeStyle as _normalizeStyle, toDisplayString as _toDisplayString, createCommentVNode as _createCommentVNode, createElementVNode as _createElementVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-none)" }
};
const _hoisted_3 = {
  class: "weft-zstack",
  style: { width: "22px", height: "22px", transform: "translate(22px, 3px)" }
};
export default _defineComponent({
  __name: "NoticeFaces",
  props: {
    faces: { type: Number, required: true },
    label: { type: String, required: true },
    more: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-notice-faces weft-zstack",
        style: { "align-items": "flex-start", "justify-content": "flex-end" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.faces, (_, at) => {
            return _openBlock(), _createElementBlock("div", {
              key: at,
              class: "weft-vstack",
              style: _normalizeStyle({ transform: `translate(${-(14 * at)}px, 0px)` })
            }, [
              _renderSlot(_ctx.$slots, "default", { index: at })
            ], 4);
          }), 128)),
          !(props.more.length === 0) ? (_openBlock(), _createElementBlock("span", {
            key: 0,
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-caption)",
              "font-weight": 800,
              color: "var(--weft-color-onAccent)",
              width: "40px",
              flex: "none",
              height: "40px",
              background: "var(--weft-color-accent)",
              "border-radius": "var(--weft-radius-pill)",
              transform: `translate(${-(14 * props.faces)}px, 0px)`,
              "text-align": "center",
              "align-content": "center"
            })
          }, _toDisplayString(props.more), 5)) : _createCommentVNode("v-if", true)
        ]),
        _createElementVNode("div", _hoisted_3, [
          _renderSlot(_ctx.$slots, "mark")
        ])
      ], 8, _hoisted_1);
    };
  }
});
