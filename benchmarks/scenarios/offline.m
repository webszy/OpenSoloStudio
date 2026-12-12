#import <Network/Network.h>
#import <WebKit/WebKit.h>

@interface OfflineProbe : NSObject <WKNavigationDelegate>
@end
@implementation OfflineProbe
- (void)webView:(WKWebView *)view didFailProvisionalNavigation:(WKNavigation *)navigation
    withError:(NSError *)error {
    fprintf(stderr, "OSSBENCH {\"kind\":\"offline_control\",\"value\":{\"domain\":\"%s\",\"code\":%ld}}\n",
            error.domain.UTF8String, (long)error.code);
}
- (void)webView:(WKWebView *)view didFinishNavigation:(WKNavigation *)navigation {
    fprintf(stderr, "OSSBENCH {\"kind\":\"offline_control\",\"value\":{\"succeeded\":true}}\n");
}
@end

void benchmark_offline(WKWebsiteDataStore *store, uint16_t port) {
    if (@available(macOS 14.0, *)) {
        NSString *service = [NSString stringWithFormat:@"%u", port];
        nw_endpoint_t endpoint = nw_endpoint_create_host("127.0.0.1", service.UTF8String);
        nw_proxy_config_t proxy = nw_proxy_config_create_socksv5(endpoint);
        nw_proxy_config_set_failover_allowed(proxy, false);
        store.proxyConfigurations = @[proxy];
        WKWebViewConfiguration *config = [WKWebViewConfiguration new];
        config.websiteDataStore = store;
        static WKWebView *control;
        static OfflineProbe *delegate;
        control = [[WKWebView alloc] initWithFrame:NSZeroRect configuration:config];
        delegate = [OfflineProbe new];
        control.navigationDelegate = delegate;
        [control loadRequest:[NSURLRequest requestWithURL:[NSURL URLWithString:@"https://192.0.2.1/"]]];
    }
}
