import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock } from "vue";
const _hoisted_1 = {
  class: "weft-lane-said weft-hstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-xs)",
    "justify-content": "flex-start",
    width: "100%"
  }
};
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-none)",
    flex: "1 1 0%",
    "min-width": "0",
    background: "var(--weft-color-inkBubble)",
    "border-radius": "var(--weft-radius-bubble)",
    border: "1px solid var(--weft-color-onMediaHairline)",
    "justify-content": "center"
  }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-hair)",
    "padding-inline": "var(--weft-space-sm)",
    "padding-block": "var(--weft-space-snug)"
  }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 700,
    color: "var(--weft-color-onMediaMuted)"
  }
};
const _hoisted_6 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 400,
    color: "var(--weft-color-onMediaMuted)",
    "--weft-line-limit": 1
  }
};
const _hoisted_7 = {
  class: "weft-flow",
  style: { gap: "var(--weft-space-fine5)" }
};
const _hoisted_8 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-onMedia)" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "LaneSaid",
  props: {
    name: { type: String, required: true },
    said: { type: String, required: true },
    inner: { type: Boolean, required: false, default: false },
    nameTint: { type: null, required: false, default: "var(--weft-color-onMedia)" },
    edge: { type: null, required: false, default: "var(--weft-color-clear)" },
    wash: { type: null, required: false, default: "var(--weft-color-clear)" },
    quoteName: { type: String, required: false, default: "" },
    quoteText: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _renderSlot(_ctx.$slots, "face"),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              flex: "1 1 0%",
              "min-width": "0",
              background: props.wash,
              "justify-content": "center"
            })
          }, [
            _createElementVNode("div", {
              class: "weft-hstack",
              style: _normalizeStyle({ width: "3px", flex: "none", background: props.edge, "justify-content": "center" })
            }, [..._cache[0] || (_cache[0] = [
              _createElementVNode("div", { class: "weft-spacer" }, null, -1)
            ])], 4),
            _createElementVNode("div", _hoisted_3, [
              !(props.quoteText.length === 0) ? (_openBlock(), _createElementBlock("div", _hoisted_4, [
                _createElementVNode("span", _hoisted_5, _toDisplayString(props.quoteName), 1),
                _createElementVNode("span", _hoisted_6, _toDisplayString(props.quoteText), 1)
              ])) : _createCommentVNode("v-if", true),
              _createElementVNode("div", _hoisted_7, [
                props.inner ? (_openBlock(), _createBlock(Icon, {
                  key: 0,
                  name: "lock",
                  tint: "var(--weft-color-onMediaMuted)"
                })) : _createCommentVNode("v-if", true),
                _renderSlot(_ctx.$slots, "level"),
                _createElementVNode("span", {
                  class: "weft-text",
                  style: _normalizeStyle({ font: "var(--weft-type-callout)", "font-weight": 700, color: props.nameTint })
                }, _toDisplayString(props.name), 5),
                _createElementVNode("span", _hoisted_8, _toDisplayString(props.said), 1)
              ])
            ])
          ], 4)
        ])
      ]);
    };
  }
});
