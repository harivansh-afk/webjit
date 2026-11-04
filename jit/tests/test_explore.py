from jit.explore import safe_link, ExplorerRecorder


def test_exploration_links_fail_closed():
    root = 'https://shop.example'
    assert safe_link(root+'/products?sort=price', 'Products', root)
    for url, text in [(root+'/cart','Cart'), (root+'/do?operation=delete','Details'),
                      (root+'/account','Sign in'), ('https://other.example/list','List'),
                      ('javascript:alert(1)','Details'), (root+'/buy-now','Buy now')]:
        assert not safe_link(url,text,root)


def test_exploration_request_safety():
    rec = ExplorerRecorder(None, 'https://example.test', [])
    assert rec.safe_request({'method':'GET','url':'https://example.test/search?q=x'})
    assert not rec.safe_request({'method':'POST','url':'https://example.test/subscribe'})
    assert not rec.safe_request({'method':'POST','url':'https://example.test/graphql','postData':'{"query":"mutation { buy }"}'})
    assert rec.safe_request({'method':'POST','url':'https://example.test/graphql','postData':'{"query":"query { products { id } }"}'})
