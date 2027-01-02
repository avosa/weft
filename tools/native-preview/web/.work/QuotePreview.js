import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, unref as _unref, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock, withCtx as _withCtx } from "vue";
const _hoisted_1 = {
  key: 0,
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_2 = {
  key: 1,
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xs)" }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_4 = {
  class: "weft-hstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-sm)", width: "100%" }
};
const _hoisted_5 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xxs)" }
};
const _hoisted_6 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)" }
};
import { t } from "./i18n.ts";
const QuoteThumbnail = { name: "QuoteThumbnail", render: () => null };
const QuoteShell = { name: "QuoteShell", render: () => null };
const WeftAvatar = { name: "WeftAvatar", render: () => null };
const WeftNameWithMark = { name: "WeftNameWithMark", render: () => null };
const WeftRichText = { name: "WeftRichText", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "QuotePreview",
  props: {
    authorId: { type: String, required: true },
    authorName: { type: String, required: true },
    authorPhotoUrl: { type: [String, null], required: false },
    text: { type: [String, null], required: false },
    unavailable: { type: Boolean, required: false, default: false },
    overMedia: { type: Boolean, required: false, default: false },
    stillUrl: { type: [String, null], required: false },
    clipUrl: { type: [String, null], required: false },
    active: { type: Boolean, required: false, default: true }
  },
  emits: ["open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createBlock(QuoteShell, {
        class: "weft-quote-preview",
        overMedia: props.overMedia,
        onTap: _cache[0] || (_cache[0] = ($event) => emit("open"))
      }, {
        default: _withCtx(() => [
          props.unavailable ? (_openBlock(), _createElementBlock("div", _hoisted_1, [
            _createVNode(Icon, { name: "eye-off" }),
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-footnote)",
                color: props.overMedia ? "var(--weft-color-onMedia)" : "var(--weft-color-fgMuted)"
              })
            }, _toDisplayString(_unref(t)("feed.this.post.isnt.available")), 5)
          ])) : (_openBlock(), _createElementBlock("div", _hoisted_2, [
            _createElementVNode("div", _hoisted_3, [
              _createVNode(Icon, { name: "quote" }),
              _createElementVNode("span", {
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-caption)",
                  color: props.overMedia ? "var(--weft-color-onMedia)" : "var(--weft-color-irisDeep)"
                })
              }, _toDisplayString(_unref(t)("feed.quote")), 5)
            ]),
            _createElementVNode("div", _hoisted_4, [
              _createElementVNode("div", _hoisted_5, [
                _createElementVNode("div", _hoisted_6, [
                  _createVNode(WeftAvatar, {
                    url: props.authorPhotoUrl,
                    name: props.authorName
                  }, null, 8, ["url", "name"]),
                  _createVNode(WeftNameWithMark, {
                    accountId: props.authorId,
                    text: props.authorName
                  }, null, 8, ["accountId", "text"])
                ]),
                props.text !== undefined ? (_openBlock(), _createBlock(WeftRichText, {
                  key: 0,
                  content: props.text,
                  lineLimit: 3,
                  overMedia: props.overMedia
                }, null, 8, ["content", "overMedia"])) : _createCommentVNode("v-if", true)
              ]),
              _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
              props.stillUrl !== undefined ? (_openBlock(), _createBlock(QuoteThumbnail, {
                key: 0,
                stillUrl: props.stillUrl,
                clipUrl: props.clipUrl,
                active: props.active
              }, null, 8, ["stillUrl", "clipUrl", "active"])) : _createCommentVNode("v-if", true)
            ])
          ]))
        ]),
        _: 1
      }, 8, ["overMedia"]);
    };
  }
});
