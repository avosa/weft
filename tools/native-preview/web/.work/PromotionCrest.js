import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, normalizeStyle as _normalizeStyle, createVNode as _createVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-promotion-crest weft-vstack",
  style: { gap: "var(--weft-space-md)", width: "100%", "padding-block": "var(--weft-space-lg)" },
  role: "group"
};
const _hoisted_2 = {
  class: "weft-zstack",
  style: { width: "160px", height: "160px", flex: "none" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", "font-weight": 800, color: "var(--weft-color-fg)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fgMuted)" }
};
import { ref } from "vue";
const LeagueCrest = { name: "LeagueCrest", render: () => null };
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "PromotionCrest",
  props: {
    code: { type: String, required: true },
    title: { type: String, required: true },
    line: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    const locked = useWeftLoop("var(--weft-duration-liquid)", "once");
    const risen = useWeftLoop("var(--weft-duration-spring)", "once");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(LeagueCrest, {
            code: props.code,
            size: 120,
            style: _normalizeStyle({ transform: `scale(${0.8 + _unref(locked) * 0.2})` })
          }, null, 8, ["code", "style"]),
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              width: "14px",
              height: "14px",
              background: "var(--weft-color-warning)",
              "border-radius": "var(--weft-radius-pill)",
              transform: `translate(0px, ${(_unref(locked) - 1) * 90}px)`,
              opacity: 1 - _unref(locked),
              "justify-content": "center"
            })
          }, [..._cache[0] || (_cache[0] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              width: "14px",
              height: "14px",
              background: "var(--weft-color-warning)",
              "border-radius": "var(--weft-radius-pill)",
              transform: `translate(${(1 - _unref(locked)) * 90}px, 0px)`,
              opacity: 1 - _unref(locked),
              "justify-content": "center"
            })
          }, [..._cache[1] || (_cache[1] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              width: "14px",
              height: "14px",
              background: "var(--weft-color-warning)",
              "border-radius": "var(--weft-radius-pill)",
              transform: `translate(0px, ${(1 - _unref(locked)) * 90}px)`,
              opacity: 1 - _unref(locked),
              "justify-content": "center"
            })
          }, [..._cache[2] || (_cache[2] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              width: "14px",
              height: "14px",
              background: "var(--weft-color-warning)",
              "border-radius": "var(--weft-radius-pill)",
              transform: `translate(${(_unref(locked) - 1) * 90}px, 0px)`,
              opacity: 1 - _unref(locked),
              "justify-content": "center"
            })
          }, [..._cache[3] || (_cache[3] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4)
        ]),
        _createElementVNode("div", {
          class: "weft-vstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-xxs)",
            opacity: _unref(risen),
            transform: `translate(0px, ${(1 - _unref(risen)) * 12}px)`
          })
        }, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.title), 1),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.line), 1)
        ], 4)
      ]);
    };
  }
});
